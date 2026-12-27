//! Puts a Painter's picture on a texture: the app's stage, a finished game's window or a video frame.
use strobe_player::{Painter, Vertex};
pub use wgpu;

pub struct Board {
    pipeline: wgpu::RenderPipeline,
    pub format: wgpu::TextureFormat,
    smooth: Option<(u32, u32, wgpu::TextureView)>,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    ramps: wgpu::Texture,
    bind: wgpu::BindGroup,
}

fn ramps(d: &wgpu::Device, p: &wgpu::RenderPipeline, rows: u32) -> (wgpu::Texture, wgpu::BindGroup) {
    let t = d.create_texture(&wgpu::TextureDescriptor { label: Some("ramps"), size: wgpu::Extent3d { width: 256, height: rows, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[] });
    let view = t.create_view(&Default::default());
    let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("ramps"), layout: &p.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }] });
    (t, bind)
}

impl Board {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("board"), source: wgpu::ShaderSource::Wgsl(include_str!("board.wgsl").into()) });
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("board"), layout: None,
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x3] })] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: Default::default(), depth_stencil: None,
            multisample: wgpu::MultisampleState { count: 4, ..Default::default() }, multiview_mask: None, cache: None,
        });
        let buffer = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let (ramps, bind) = ramps(d, &pipeline, 64);
        Board { pipeline, format, smooth: None, vertices: buffer(wgpu::BufferUsages::VERTEX), indices: buffer(wgpu::BufferUsages::INDEX), ramps, bind }
    }

    /// Draws a picture of w by h pixels over the back colour.
    pub fn draw(&mut self, d: &wgpu::Device, q: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, (w, h): (u32, u32), back: [f32; 3], painter: &mut Painter) {
        for v in &mut painter.mesh.vertices { v.pos = [v.pos[0] / w as f32 * 2.0 - 1.0, 1.0 - v.pos[1] / h as f32 * 2.0]; }
        if self.smooth.as_ref().is_none_or(|m| (m.0, m.1) != (w, h)) {
            let t = d.create_texture(&wgpu::TextureDescriptor { label: Some("board"), size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 4, dimension: wgpu::TextureDimension::D2, format: self.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
            self.smooth = Some((w, h, t.create_view(&Default::default())));
        }
        let rows = (painter.ramps.len() as u32).min(d.limits().max_texture_dimension_2d);
        if rows > self.ramps.height() { (self.ramps, self.bind) = ramps(d, &self.pipeline, rows.next_power_of_two()); }
        if rows > 0 {
            q.write_texture(self.ramps.as_image_copy(), &bytemuck::cast_slice(&painter.ramps)[..rows as usize * 1024], wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(1024), rows_per_image: None }, wgpu::Extent3d { width: 256, height: rows, depth_or_array_layers: 1 });
        }
        let mesh = &painter.mesh;
        let (vertices, indices): (&[u8], &[u8]) = (bytemuck::cast_slice(&mesh.vertices), bytemuck::cast_slice(&mesh.indices));
        for (buffer, data, usage) in [(&mut self.vertices, vertices, wgpu::BufferUsages::VERTEX), (&mut self.indices, indices, wgpu::BufferUsages::INDEX)] {
            if buffer.size() < data.len() as u64 {
                *buffer = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (data.len() as u64 * 3 / 2).next_multiple_of(4), usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            }
            if !data.is_empty() { q.write_buffer(buffer, 0, data); }
        }
        let Some((_, _, smooth)) = &self.smooth else { return };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("board"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: smooth, depth_slice: None, resolve_target: Some(target), ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: back[0] as f64, g: back[1] as f64, b: back[2] as f64, a: 1.0 }), store: wgpu::StoreOp::Discard } })],
            depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
    }
}
