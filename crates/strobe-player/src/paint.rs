//! Turns shapes into triangles for the graphics card.
use crate::art::{Art, Library, Paint};
use crate::format::{Blend, Kind, Scene, Shape, color};
use crate::tween::shapes_at;
use lyon::math::{Point, Transform, Vector, vector};
use lyon::path::{LineCap, LineJoin, Path};
use lyon::tessellation::*;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub color: [f32; 4],
    /// Where it is in a gradient, and which ramp that uses: n + 1 for across, -n - 1 for
    /// out from the middle, 0 for a plain colour.
    pub grad: [f32; 3],
}

/// A gradient's colours, laid out as a row of pixels.
pub type Ramp = [[u8; 4]; 256];

/// What the graphics card does, in order. Ranges are of the mesh's indices.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Draw(Range<u32>),
    /// From here on, only what is within these triangles shows. Unclip has the same range and ends it.
    Clip(Range<u32>), Unclip(Range<u32>),
    /// What follows is drawn by itself, then laid over the rest as one picture.
    Push { opacity: f32, blend: Blend }, Pop,
}

/// Art as triangles in its own coordinates, for one size on screen. Kept, since most art shows on many frames.
struct Mesh { of: Arc<Art>, points: Vec<Dot>, indices: Vec<u32>, paints: Vec<Paint> }
struct Dot { at: Point, push: Vector, paint: u32 }
const KEEP: usize = 2000;

pub struct Painter {
    pub mesh: VertexBuffers<Vertex, u32>,
    pub ramps: Vec<Ramp>,
    pub steps: Vec<Step>,
    /// How many indices are in a step already.
    drawn: u32,
    /// The clips that have not ended.
    clips: Vec<Range<u32>>,
    known: HashMap<Vec<u8>, usize>,
    art: HashMap<(String, Option<String>, u16, i8), Arc<Mesh>>,
    fill: FillTessellator,
    stroke: StrokeTessellator,
    /// From the scene to the view's pixels.
    view: Transform,
    scale: f32,
}

impl Default for Painter { fn default() -> Self { Self::new() } }

impl Painter {
    pub fn new() -> Self { Painter { mesh: VertexBuffers::new(), ramps: vec![], steps: vec![], drawn: 0, clips: vec![], known: HashMap::new(), art: HashMap::new(), fill: FillTessellator::new(), stroke: StrokeTessellator::new(), view: Transform::identity(), scale: 1.0 } }

    /// Starts a picture where a scene point p lands on the pixel origin + p * scale.
    pub fn begin(&mut self, origin: [f32; 2], scale: f32) {
        self.mesh.clear();
        self.ramps.clear();
        self.known.clear();
        self.steps.clear();
        self.drawn = 0;
        self.clips.clear();
        self.scale = scale;
        self.view = Transform::scale(scale, scale).then_translate(vector(origin[0], origin[1]));
    }

    /// Puts what was drawn since the last step in a step of its own. The board does this before it draws.
    pub fn finish(&mut self) { let r = self.fresh(); if !r.is_empty() { self.steps.push(Step::Draw(r)); } }

    /// The indices that are in no step yet, which from now on count as in one.
    fn fresh(&mut self) -> Range<u32> {
        let from = std::mem::replace(&mut self.drawn, self.mesh.indices.len() as u32);
        from..self.drawn
    }

    /// Until unclip, only what is within the outline shows. The outline is drawn with fill; several that overlap
    /// count as one. It may not call clip or push. A clip begun inside a push ends inside it, and the other way round.
    pub fn clip(&mut self, outline: impl FnOnce(&mut Self)) {
        self.finish();
        outline(self);
        let r = self.fresh();
        self.steps.push(Step::Clip(r.clone()));
        self.clips.push(r);
    }

    pub fn unclip(&mut self) {
        self.finish();
        if let Some(r) = self.clips.pop() { self.steps.push(Step::Unclip(r)); }
    }

    /// Until pop, everything is drawn by itself, then laid over the rest as one picture. This costs time on every frame.
    pub fn push(&mut self, opacity: f32, blend: Blend) { self.finish(); self.steps.push(Step::Push { opacity, blend }); }

    pub fn pop(&mut self) { self.finish(); self.steps.push(Step::Pop); }

    /// How many scene units a pixel covers.
    pub fn pixel(&self) -> f32 { 1.0 / self.scale.max(0.0001) }

    pub fn fill(&mut self, path: &Path, color: [f32; 4]) {
        let view = self.view;
        let _ = self.fill.tessellate_path(path, &FillOptions::tolerance(0.15 * self.pixel()).with_fill_rule(FillRule::NonZero),
            &mut BuffersBuilder::new(&mut self.mesh, |v: FillVertex| Vertex { pos: view.transform_point(v.position()).to_array(), color, grad: [0.0; 3] }));
    }

    pub fn stroke(&mut self, path: &Path, width: f32, color: [f32; 4]) {
        let view = self.view;
        let _ = self.stroke.tessellate_path(path, &round(0.15 * self.pixel()).with_line_width(width),
            &mut BuffersBuilder::new(&mut self.mesh, |v: StrokeVertex| Vertex { pos: view.transform_point(v.position()).to_array(), color, grad: [0.0; 3] }));
    }

    pub fn shape(&mut self, s: &Shape, library: &Library) {
        if s.blend != Blend::Normal {
            self.push(s.opacity, s.blend);
            self.shape(&Shape { opacity: 1.0, blend: Blend::Normal, ..s.clone() }, library);
            return self.pop()
        }
        if s.kind == Kind::Art { return self.art(s, library) }
        let path = s.path();
        let ink = |c: &Option<String>| c.as_deref().and_then(color).map(|mut c| { c[3] *= s.opacity; c });
        if let Some(c) = ink(&s.fill) { self.fill(&path, c); }
        if let Some(c) = ink(&s.stroke).filter(|_| s.width > 0.0) { self.stroke(&path, s.width, c); }
    }

    /// A whole frame of a scene, without its background.
    pub fn scene(&mut self, scene: &Scene, frame: u32, library: &Library) {
        for l in scene.layers.iter().filter(|l| !l.hidden) { for s in shapes_at(l, frame) { self.shape(&s, library); } }
    }

    fn art(&mut self, s: &Shape, library: &Library) {
        let Some((src, art)) = s.src.as_ref().and_then(|n| library.get_key_value(n)) else { return };
        let to = s.to.as_ref().and_then(|n| library.get_key_value(n));
        let mix = (s.mix * 512.0).round() / 512.0;
        let size = to.map_or(art.size, |(_, b)| std::array::from_fn(|i| art.size[i] + (b.size[i] - art.size[i]) * mix));
        let place = s.placing(size).then(&self.view);
        let zoom = (s.w / size[0].max(1e-6)).abs().max((s.h / size[1].max(1e-6)).abs()) * self.scale;
        if s.opacity <= 0.0 || zoom <= 0.0 { return }
        // Curves are cut finely enough for this size; the next step up is cut again.
        let step = zoom.log2().ceil().clamp(-20.0, 20.0) as i8;
        let key = (src.clone(), to.map(|t| t.0.clone()), (mix * 512.0) as u16, step);
        let mesh = match self.art.get(&key) {
            // A changed file is a new Art, and is cut again.
            Some(m) if Arc::ptr_eq(&m.of, art) => m.clone(),
            _ => {
                if self.art.len() >= KEEP { self.art.clear(); }
                let tolerance = 0.2 / (step as f32).exp2();
                let m = Arc::new(match to { Some((_, b)) => self.cut(art, &art.mix(b, mix), tolerance), None => self.cut(art, art, tolerance) });
                self.art.insert(key, m.clone());
                m
            }
        };
        let over = s.tint.as_deref().and_then(color).filter(|_| s.tinted > 0.0);
        let ink = |mut c: [f32; 4]| { if let Some(t) = s.tone { for i in 0..3 { c[i] = (c[i] * t[i] + t[i + 3]).clamp(0.0, 1.0); } } if let Some(t) = over { for i in 0..3 { c[i] += (t[i] - c[i]) * s.tinted; } } c[3] *= s.opacity; c };
        let looks: Vec<([f32; 4], Option<(Transform, bool, f32)>)> = mesh.paints.iter().map(|p| match p {
            Paint::Solid(c) => (ink(*c), None),
            Paint::Gradient(g) => {
                let stops: Vec<_> = g.stops.iter().map(|(at, c)| (*at, ink(*c))).collect();
                ([1.0; 4], Some((g.place, g.radial, self.ramp(&stops) as f32 + 1.0)))
            }
        }).collect();
        let first = self.mesh.vertices.len() as u32;
        // Half a hairline: at least a pixel wide in all, and wider on large pictures.
        let hair = (self.scale * 0.5).max(0.5);
        self.mesh.vertices.extend(mesh.points.iter().map(|d| {
            let (color, grad) = &looks[d.paint as usize];
            let mut pos = place.transform_point(d.at);
            if d.push != Vector::zero() { let v = place.transform_vector(d.push); if v.length() > 1e-6 { pos += v.normalize() * hair; } }
            let grad = grad.map_or([0.0; 3], |(g, radial, row)| { let p = g.transform_point(d.at); [p.x, p.y, if radial { -row } else { row }] });
            Vertex { pos: pos.to_array(), color: *color, grad }
        }));
        self.mesh.indices.extend(mesh.indices.iter().map(|i| i + first));
    }

    fn cut(&mut self, of: &Arc<Art>, art: &Art, tolerance: f32) -> Mesh {
        let (mut out, mut paints) = (VertexBuffers::<Dot, u32>::new(), vec![]);
        for p in &art.parts {
            if let Some(f) = &p.fill {
                let paint = paints.len() as u32;
                paints.push(f.clone());
                let _ = self.fill.tessellate_path(&p.path, &FillOptions::tolerance(tolerance).with_fill_rule(p.rule), &mut BuffersBuilder::new(&mut out, |v: FillVertex| Dot { at: v.position(), push: Vector::zero(), paint }));
            }
            if let Some(s) = &p.stroke {
                let paint = paints.len() as u32;
                paints.push(s.paint.clone());
                let _ = self.stroke.tessellate_path(&p.path, &round(tolerance).with_line_width(if s.hairline { tolerance.min(0.05) } else { s.width.max(1e-4) }), &mut BuffersBuilder::new(&mut out, |v: StrokeVertex| {
                    if s.hairline { Dot { at: v.position_on_path(), push: v.normal(), paint } } else { Dot { at: v.position(), push: Vector::zero(), paint } }
                }));
            }
        }
        Mesh { of: of.clone(), points: out.vertices, indices: out.indices, paints }
    }

    /// The row of a gradient's colours in this picture.
    fn ramp(&mut self, stops: &[(f32, [f32; 4])]) -> usize {
        let key: Vec<u8> = stops.iter().flat_map(|(at, c)| [(at * 255.0) as u8, (c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (c[3] * 255.0) as u8]).collect();
        if let Some(i) = self.known.get(&key) { return *i }
        let ramp: Ramp = std::array::from_fn(|i| {
            let t = i as f32 / 255.0;
            let next = stops.iter().position(|s| s.0 >= t).unwrap_or(stops.len() - 1);
            let (a, b) = (stops[next.saturating_sub(1)], stops[next]);
            let k = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 1.0 };
            std::array::from_fn(|i| ((a.1[i] + (b.1[i] - a.1[i]) * k).clamp(0.0, 1.0) * 255.0).round() as u8)
        });
        self.ramps.push(ramp);
        self.known.insert(key, self.ramps.len() - 1);
        self.ramps.len() - 1
    }
}

fn round(tolerance: f32) -> StrokeOptions { StrokeOptions::tolerance(tolerance).with_line_cap(LineCap::Round).with_line_join(LineJoin::Round) }
