//! Puts a Painter's picture on a texture: the app's stage, a finished game's window or a video frame.
use std::collections::HashMap;
use std::sync::Arc;
use strobe_player::{Blend, Painter, Picture, Step, Vertex};
pub use wgpu;

pub struct Board {
    draw: wgpu::RenderPipeline,
    clip: wgpu::RenderPipeline,
    unclip: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    picture: wgpu::RenderPipeline,
    pub format: wgpu::TextureFormat,
    size: (u32, u32),
    /// The picture itself, then one for each layer inside another. Made when a scene needs them.
    levels: Vec<Level>,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// How each layer is laid over the one below and how each picture is coloured: a slot for each, in the order of the steps.
    looks: wgpu::Buffer,
    ramps: wgpu::Texture,
    bind: wgpu::BindGroup,
    /// How a picture is enlarged: smooth, or with hard pixels.
    smooth: wgpu::Sampler,
    crisp: wgpu::Sampler,
    /// The pictures on the graphics card, by the address of their Arc.
    held: HashMap<usize, Held>,
    /// How many times it has drawn.
    turn: u64,
}

/// Holding the picture keeps its address from being used for another one.
struct Held { _of: Arc<Picture>, view: wgpu::TextureView, last: u64 }
/// A picture that was not drawn for this many turns leaves the graphics card.
const KEEP: u64 = 120;

/// What a layer is drawn on. The mask holds how many clips a pixel is inside.
struct Level { smooth: wgpu::TextureView, mask: wgpu::TextureView, flat: wgpu::TextureView }

/// Bytes for each layer or picture in `looks`: every graphics card can begin a binding at a multiple of this.
const SLOT: usize = 256;

impl Level {
    fn new(d: &wgpu::Device, format: wgpu::TextureFormat, (width, height): (u32, u32)) -> Self {
        let make = |label, sample_count, format, usage| d.create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage, view_formats: &[] }).create_view(&Default::default());
        Level { smooth: make("smooth", 4, format, wgpu::TextureUsages::empty()), mask: make("mask", 4, wgpu::TextureFormat::Stencil8, wgpu::TextureUsages::empty()), flat: make("flat", 1, format, wgpu::TextureUsages::TEXTURE_BINDING) }
    }
}

fn ramps(d: &wgpu::Device, p: &wgpu::RenderPipeline, rows: u32) -> (wgpu::Texture, wgpu::BindGroup) {
    let t = d.create_texture(&wgpu::TextureDescriptor { label: Some("ramps"), size: wgpu::Extent3d { width: 256, height: rows, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[] });
    let view = t.create_view(&Default::default());
    let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("ramps"), layout: &p.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }] });
    (t, bind)
}

/// Puts a picture on the graphics card. When that takes no picture of this size, a smaller level is the largest one.
fn upload(d: &wgpu::Device, q: &wgpu::Queue, p: &Picture) -> wgpu::TextureView {
    let size = |level: usize| p.size.map(|n| (n >> level).max(1));
    let most = d.limits().max_texture_dimension_2d;
    let from = (0..p.levels.len()).find(|l| size(*l).iter().all(|n| *n <= most)).unwrap_or(0);
    let extent = |level: usize| { let [width, height] = size(level); wgpu::Extent3d { width, height, depth_or_array_layers: 1 } };
    let t = d.create_texture(&wgpu::TextureDescriptor { label: Some("picture"), size: extent(from), mip_level_count: (p.levels.len() - from) as u32, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[] });
    for (i, pixels) in p.levels.iter().enumerate().skip(from) {
        let to = wgpu::TexelCopyTextureInfo { mip_level: (i - from) as u32, ..t.as_image_copy() };
        q.write_texture(to, pixels, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size(i)[0] * 4), rows_per_image: None }, extent(i));
    }
    t.create_view(&Default::default())
}

/// Writes data into a buffer, which is made again when it is too small.
fn put(d: &wgpu::Device, q: &wgpu::Queue, buffer: &mut wgpu::Buffer, data: &[u8]) {
    if data.is_empty() { return }
    if buffer.size() < data.len() as u64 {
        *buffer = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (data.len() as u64 * 3 / 2).next_multiple_of(4), usage: buffer.usage(), mapped_at_creation: false });
    }
    q.write_buffer(buffer, 0, data);
}

impl Board {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let texture = |binding, filterable| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None };
        let look = wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let how = wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let layout = |entries: &[wgpu::BindGroupLayoutEntry]| {
            let group = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries });
            d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&group)], immediate_size: 0 })
        };
        let shader = |label, text: &str| d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(text.into()) });
        let corner = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x3] })];
        let pipeline = |label, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, buffers: &[Option<wgpu::VertexBufferLayout>], blend, write_mask, pass_op| {
            let face = wgpu::StencilFaceState { compare: wgpu::CompareFunction::Equal, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op };
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label), layout: Some(layout),
                vertex: wgpu::VertexState { module, entry_point: Some("vs"), compilation_options: Default::default(), buffers },
                fragment: Some(wgpu::FragmentState { module, entry_point: Some("fs"), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(blend), write_mask })] }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Stencil8, depth_write_enabled: None, depth_compare: None, stencil: wgpu::StencilState { front: face, back: face, read_mask: 0xff, write_mask: 0xff }, bias: Default::default() }),
                multisample: wgpu::MultisampleState { count: 4, ..Default::default() }, multiview_mask: None, cache: None,
            })
        };
        let (board, layer) = (shader("board", include_str!("board.wgsl")), shader("layer", include_str!("layer.wgsl")));
        let (one, three) = (layout(&[texture(0, false)]), layout(&[texture(0, false), texture(1, false), look]));
        use wgpu::{BlendState, ColorWrites, StencilOperation};
        let shapes = |label, writes, pass_op| pipeline(label, &one, &board, &corner, BlendState::ALPHA_BLENDING, writes, pass_op);
        let draw = shapes("draw", ColorWrites::ALL, StencilOperation::Keep);
        let clip = shapes("clip", ColorWrites::empty(), StencilOperation::IncrementClamp);
        let unclip = shapes("unclip", ColorWrites::empty(), StencilOperation::DecrementClamp);
        let over = pipeline("over", &three, &layer, &[], BlendState::PREMULTIPLIED_ALPHA_BLENDING, ColorWrites::ALL, StencilOperation::Keep);
        let picture = pipeline("picture", &layout(&[texture(0, true), how, look]), &shader("picture", include_str!("picture.wgsl")), &corner, BlendState::PREMULTIPLIED_ALPHA_BLENDING, ColorWrites::ALL, StencilOperation::Keep);
        let sampler = |label, filter, mipmap_filter| d.create_sampler(&wgpu::SamplerDescriptor { label: Some(label), mag_filter: filter, min_filter: filter, mipmap_filter, ..Default::default() });
        let smooth = sampler("smooth", wgpu::FilterMode::Linear, wgpu::MipmapFilterMode::Linear);
        let crisp = sampler("crisp", wgpu::FilterMode::Nearest, wgpu::MipmapFilterMode::Nearest);
        let buffer = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let (ramps, bind) = ramps(d, &draw, 64);
        Board { draw, clip, unclip, over, picture, format, size: (0, 0), levels: vec![], vertices: buffer(wgpu::BufferUsages::VERTEX), indices: buffer(wgpu::BufferUsages::INDEX), looks: buffer(wgpu::BufferUsages::UNIFORM), ramps, bind, smooth, crisp, held: HashMap::new(), turn: 0 }
    }

    /// Draws a picture of w by h pixels over the back colour.
    pub fn draw(&mut self, d: &wgpu::Device, q: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, (w, h): (u32, u32), back: [f32; 3], painter: &mut Painter) {
        painter.finish();
        for v in &mut painter.mesh.vertices { v.pos = [v.pos[0] / w as f32 * 2.0 - 1.0, 1.0 - v.pos[1] / h as f32 * 2.0]; }
        let rows = (painter.ramps.len() as u32).min(d.limits().max_texture_dimension_2d);
        if rows > self.ramps.height() { (self.ramps, self.bind) = ramps(d, &self.draw, rows.next_power_of_two()); }
        if rows > 0 {
            q.write_texture(self.ramps.as_image_copy(), &bytemuck::cast_slice(&painter.ramps)[..rows as usize * 1024], wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(1024), rows_per_image: None }, wgpu::Extent3d { width: 256, height: rows, depth_or_array_layers: 1 });
        }
        put(d, q, &mut self.vertices, bytemuck::cast_slice(&painter.mesh.vertices));
        put(d, q, &mut self.indices, bytemuck::cast_slice(&painter.mesh.indices));
        let steps = &painter.steps;
        self.turn += 1;
        for p in &painter.pictures { self.held.entry(Arc::as_ptr(p) as usize).or_insert_with(|| Held { _of: p.clone(), view: upload(d, q, p), last: 0 }).last = self.turn; }
        self.held.retain(|_, h| self.turn - h.last < KEEP);
        // The numbers of the layers and pictures, and how many are inside one another at most.
        // Pictures that look the same share a slot: a map can have thousands.
        let (mut looks, mut deep, mut most) = (vec![], 0, 0);
        let (mut slots, mut same) = (vec![], HashMap::new());
        for s in steps {
            match s {
                Step::Push { opacity, blend } => {
                    let mut slot = [0u8; SLOT];
                    slot[..4].copy_from_slice(&opacity.to_ne_bytes());
                    slot[4..8].copy_from_slice(&(*blend as u32).to_ne_bytes());
                    slots.push((looks.len() / SLOT) as u64);
                    looks.extend(slot);
                    deep += 1;
                    most = deep.max(most);
                }
                Step::Picture { opacity, tone: [r, g, b, more @ ..], .. } => {
                    let mut slot = [0u8; SLOT];
                    let look = [*r, *g, *b, *opacity, more[0], more[1], more[2]];
                    slot[..28].copy_from_slice(bytemuck::bytes_of(&look));
                    slots.push(*same.entry(look.map(f32::to_bits)).or_insert_with(|| { looks.extend(slot); (looks.len() / SLOT - 1) as u64 }));
                }
                Step::Pop => deep -= 1,
                _ => {}
            }
        }
        put(d, q, &mut self.looks, &looks);
        if self.size != (w, h) { self.size = (w, h); self.levels.clear(); }
        while self.levels.len() <= most { self.levels.push(Level::new(d, self.format, self.size)); }

        // One pass runs until a layer begins or ends. `open` has the slots of the layers that are not finished,
        // `depths` how many clips each level is inside, `n` the next in `slots`.
        let mut dressed: HashMap<(usize, bool, u64), wgpu::BindGroup> = HashMap::new();
        let (mut open, mut depths, mut fresh, mut i, mut n) = (vec![], vec![0u32], true, 0, 0);
        loop {
            let level = depths.len() - 1;
            let end = steps[i..].iter().position(|s| matches!(s, Step::Push { .. } | Step::Pop)).map_or(steps.len(), |k| i + k);
            let resolve = match steps.get(end) {
                None => Some(target),
                Some(Step::Push { blend: Blend::Normal, .. }) => None,
                // A finished layer, or what a blend mode has to look at.
                _ => Some(&self.levels[level].flat),
            };
            let clear = match level { 0 => wgpu::Color { r: back[0] as f64, g: back[1] as f64, b: back[2] as f64, a: 1.0 }, _ => wgpu::Color::TRANSPARENT };
            let keep = matches!(steps.get(end), Some(Step::Push { .. }));
            {
                let mut pass = self.pass(encoder, level, resolve, fresh.then_some(clear), keep);
                pass.set_vertex_buffer(0, self.vertices.slice(..));
                pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
                let depth = &mut depths[level];
                let mut last = None;
                for s in &steps[i..end] {
                    let mut own = None;
                    let (pipeline, range, at) = match s {
                        Step::Draw(r) => (&self.draw, r, *depth),
                        Step::Clip(r) => { *depth += 1; (&self.clip, r, *depth - 1) }
                        Step::Unclip(r) => { *depth -= 1; (&self.unclip, r, *depth + 1) }
                        Step::Picture { range, picture, crisp, .. } => {
                            let key = (*picture, *crisp, slots[n]);
                            dressed.entry(key).or_insert_with(|| self.dress(d, &painter.pictures[*picture], *crisp, slots[n]));
                            own = Some(key);
                            n += 1;
                            (&self.picture, range, *depth)
                        }
                        _ => continue,
                    };
                    // Nothing is said again that is so already.
                    let now = (std::ptr::from_ref(pipeline), own, at);
                    if last != Some(now) {
                        if last.is_none_or(|l| l.0 != now.0) { pass.set_pipeline(pipeline); }
                        pass.set_bind_group(0, own.map_or(&self.bind, |k| &dressed[&k]), &[]);
                        pass.set_stencil_reference(at);
                        last = Some(now);
                    }
                    pass.draw_indexed(range.clone(), 0, 0..1);
                }
            }
            match steps.get(end) {
                None => break,
                Some(Step::Push { .. }) => { open.push(slots[n]); n += 1; depths.push(0); fresh = true; }
                Some(_) => {
                    depths.pop();
                    if let Some(slot) = open.pop() { self.lay(d, encoder, level, slot, depths[level - 1]); }
                    fresh = false;
                }
            }
            i = end + 1;
        }
    }

    /// What the shader needs for one picture.
    fn dress(&self, d: &wgpu::Device, p: &Arc<Picture>, crisp: bool, slot: u64) -> wgpu::BindGroup {
        let look = wgpu::BufferBinding { buffer: &self.looks, offset: slot * SLOT as u64, size: wgpu::BufferSize::new(32) };
        let view = &self.held[&(Arc::as_ptr(p) as usize)].view;
        d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("picture"), layout: &self.picture.get_bind_group_layout(0), entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(if crisp { &self.crisp } else { &self.smooth }) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Buffer(look) },
        ] })
    }

    /// Begins drawing on a level: over a colour, or over what is there.
    fn pass<'a>(&self, encoder: &'a mut wgpu::CommandEncoder, level: usize, resolve_target: Option<&wgpu::TextureView>, clear: Option<wgpu::Color>, keep: bool) -> wgpu::RenderPass<'a> {
        let store = if keep { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard };
        let Level { smooth, mask, .. } = &self.levels[level];
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("board"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: smooth, depth_slice: None, resolve_target, ops: wgpu::Operations { load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear), store } })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: mask, depth_ops: None, stencil_ops: Some(wgpu::Operations { load: if clear.is_some() { wgpu::LoadOp::Clear(0) } else { wgpu::LoadOp::Load }, store }) }),
            timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
        })
    }

    /// Lays a finished level over the one below, within that one's clips. A pass of its own, because the shader reads the one below.
    fn lay(&self, d: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, level: usize, slot: u64, clips: u32) {
        let picture = |binding, level: usize| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(&self.levels[level].flat) };
        let look = wgpu::BufferBinding { buffer: &self.looks, offset: slot * SLOT as u64, size: wgpu::BufferSize::new(16) };
        let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("layer"), layout: &self.over.get_bind_group_layout(0), entries: &[picture(0, level), picture(1, level - 1), wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Buffer(look) }] });
        let mut pass = self.pass(encoder, level - 1, None, None, true);
        pass.set_pipeline(&self.over);
        pass.set_bind_group(0, &bind, &[]);
        pass.set_stencil_reference(clips);
        pass.draw(0..3, 0..1);
    }
}
