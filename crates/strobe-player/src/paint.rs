//! Turns shapes into triangles for the graphics card.
use crate::art::{Art, Library, Paint};
use crate::format::{Blend, Kind, Scene, Shape, color};
use crate::map::{Kept, Mark, Placed, Sign};
use crate::picture::Picture;
use crate::play::{self, Now, Open, Place};
use crate::settings::{self, Values, tied};
use crate::text::Laid;
use lyon::math::{Point, Transform, Vector, point, vector};
use lyon::path::{LineCap, LineJoin, Path};
use lyon::tessellation::*;
use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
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
    /// One of the painter's pictures. The vertices' grad says which part of it goes where, from 0 to 1. With a third
    /// number it is the tile of a map: where it lies there and the zoom, and the color says where the map begins.
    Picture { range: Range<u32>, picture: usize, crisp: bool, opacity: f32, tone: [f32; 6] },
    /// From here on, only what is within these triangles shows. Unclip has the same range and ends it.
    Clip(Range<u32>), Unclip(Range<u32>),
    /// What follows is drawn by itself, then laid over the rest as one picture.
    Push { opacity: f32, blend: Blend }, Pop,
}

/// Art as triangles in its own coordinates, for one size on screen. Kept, since most art shows on many frames.
pub(crate) struct Mesh { of: Arc<Art>, pub points: Vec<Dot>, pub indices: Vec<u32>, pub paints: Vec<Paint> }
pub(crate) struct Dot { pub at: Point, pub push: Vector, pub paint: u32 }
const KEEP: usize = 2000;

/// A text as triangles, for one size on screen: the letters it was laid out as, the step of zoom, and the width of its outline.
type Cut = (usize, i8, Option<u32>);

pub struct Painter {
    pub mesh: VertexBuffers<Vertex, u32>,
    pub ramps: Vec<Ramp>,
    pub steps: Vec<Step>,
    /// The pictures that the steps use, each one once.
    pub pictures: Vec<Arc<Picture>>,
    /// What a running game has on its maps, cells it colours, and what lies on cells. All are given for each picture, after `begin`.
    pub placed: Vec<Placed>, pub marks: Vec<Mark>, pub signs: Vec<Sign>,
    pub(crate) maps: Kept,
    /// How many indices are in a step already.
    pub(crate) drawn: u32,
    /// The clips that have not ended.
    pub(crate) clips: Vec<Range<u32>>,
    known: HashMap<Vec<u8>, usize>,
    art: HashMap<(String, Option<String>, u16, i8), Arc<Mesh>>,
    /// With the letters, so that their address is not given to others meanwhile.
    letters: HashMap<Cut, (Arc<Laid>, Arc<VertexBuffers<Point, u32>>)>,
    fill: FillTessellator,
    stroke: StrokeTessellator,
    /// From the scene to the view's pixels.
    pub(crate) view: Transform,
    pub(crate) scale: f32,
    /// Half a hairline, in the view's pixels. The same inside a holder that stretches.
    pub(crate) hair: f32,
    /// What every colour is multiplied by, then what is added to it.
    pub(crate) tone: [f32; 6],
}

/// Says what an instance shows, in place of the clock worked out from the frame: a game that runs.
pub trait Living {
    /// "holder" is what is being drawn, "layer" the id of one of its layers, "shape" an instance on it. None: draw nothing.
    fn node(&self, holder: u32, layer: &str, shape: &Shape) -> Option<Shown<'_>>;
    /// Whether instances in this holder have a depth, or are to be seen though their layer is hidden.
    fn arranged(&self, holder: u32) -> bool;
    /// The instances that code has put in this holder, back to front. They are on no layer, in front of all of them.
    fn added(&self, holder: u32) -> Vec<Shape>;
    /// What stands on a map, by the number of the instance that shows it. All of it is held by that instance and on no layer.
    fn placed(&self, map: u32) -> Vec<Placed>;
    /// The cells of a map that code has coloured, the lowest first.
    fn marks(&self, map: u32) -> &[Mark];
}

/// What an instance shows now. "shape" is as it is to be drawn.
pub struct Shown<'a> { pub id: u32, pub now: Now, pub shape: Shape, pub depth: Option<f64>, pub clip: &'a Scene, pub values: &'a Values }

/// Where we are while drawing.
#[derive(Clone, Copy)]
pub(crate) struct At<'a> { pub place: Place<'a>, pub library: &'a Library,
    /// The settings of the clip or scene we are in.
    pub values: &'a Values,
    /// In a running game: who knows its instances, and the number of the one we are in.
    pub living: Option<(&'a dyn Living, u32)> }

static NONE: Values = Values::new();

impl<'a> At<'a> {
    pub fn node(&self, s: &Shape) -> Option<Shown<'a>> { let (living, holder) = self.living?; living.node(holder, self.place.layer.map_or("", |(l, _)| &l.id), s) }

    /// Whether code moves things in this clip out of their order, or shows what is on a hidden layer.
    pub fn arranged(&self) -> bool { self.living.is_some_and(|(l, holder)| l.arranged(holder)) }

    /// What the clip or scene we are in shows at a size, with what code has added to it.
    pub fn lay<'b>(&self, clip: &'b Scene, s: &Shape, now: Now, deep: usize) -> ([f32; 2], Vec<(Shape, Place<'b>)>) {
        let (size, mut shapes) = play::lay(clip, s, now, deep, self.values, self.arranged());
        if let Some((l, holder)) = self.living { shapes.extend(l.added(holder).into_iter().map(|s| (s, Place { now, layer: None, deep }))); }
        (size, shapes)
    }

    /// The order to draw shapes in that are beside each other.
    pub fn order<'b>(&self, shapes: impl ExactSizeIterator<Item = (&'b Shape, Place<'a>)>) -> Vec<usize> {
        if !self.arranged() { return (0..shapes.len()).collect() }
        play::order(&shapes.map(|(s, place)| if matches!(s.kind, Kind::Clip | Kind::Map) { At { place, ..*self }.node(s)?.depth } else { None }).collect::<Vec<_>>())
    }
}

pub(crate) const PLAIN: [f32; 6] = [1.0, 1.0, 1.0, 0.0, 0.0, 0.0];

/// One tone over another.
fn over(outer: [f32; 6], inner: [f32; 6]) -> [f32; 6] {
    std::array::from_fn(|i| if i < 3 { outer[i] * inner[i] } else { outer[i - 3] * inner[i] + outer[i] })
}

impl Default for Painter { fn default() -> Self { Self::new() } }

impl Painter {
    pub fn new() -> Self { Painter { mesh: VertexBuffers::new(), ramps: vec![], steps: vec![], pictures: vec![], placed: vec![], marks: vec![], signs: vec![], maps: Kept::default(), drawn: 0, clips: vec![], known: HashMap::new(), art: HashMap::new(), letters: HashMap::new(), fill: FillTessellator::new(), stroke: StrokeTessellator::new(), view: Transform::identity(), scale: 1.0, hair: 0.5, tone: PLAIN } }

    /// Starts a picture where a scene point p lands on the pixel origin + p * scale.
    pub fn begin(&mut self, origin: [f32; 2], scale: f32) {
        self.mesh.clear();
        self.ramps.clear();
        self.known.clear();
        self.steps.clear();
        self.pictures.clear();
        self.placed.clear();
        self.marks.clear();
        self.signs.clear();
        self.drawn = 0;
        self.clips.clear();
        self.scale = scale;
        // At least a pixel wide in all, and wider on large pictures.
        self.hair = (scale * 0.5).max(0.5);
        self.tone = PLAIN;
        self.view = Transform::scale(scale, scale).then_translate(vector(origin[0], origin[1]));
    }

    /// Puts what was drawn since the last step in a step of its own. The board does this before it draws.
    pub fn finish(&mut self) { let r = self.fresh(); if !r.is_empty() { self.steps.push(Step::Draw(r)); } }

    /// The indices that are in no step yet, which from now on count as in one.
    pub(crate) fn fresh(&mut self) -> Range<u32> {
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

    /// A shape by itself. An instance of a clip shows the frame it starts from.
    pub fn shape(&mut self, s: &Shape, library: &Library) { self.placed(s, At { place: Place::LOOSE, library, values: &NONE, living: None }); }

    fn placed(&mut self, s: &Shape, at: At) {
        if s.kind == Kind::Clip { return self.instance(s, at) }
        if s.kind == Kind::Map && let Some((living, _)) = at.living {
            let Some(Shown { id, shape, .. }) = at.node(s) else { return };
            return self.whole_map(&shape, At { living: Some((living, id)), ..at })
        }
        if s.opacity <= 0.0 { return }
        // On a hidden layer only the instances that code shows are drawn. A film leaves such layers out before this.
        let hidden = at.living.is_some() && at.place.layer.is_some_and(|(l, _)| l.hidden);
        if hidden && s.inside.is_empty() { return }
        if s.kind == Kind::Map { return self.whole_map(s, at) }
        // What holds shapes is seen through as one picture, without its own overlaps.
        if s.blend == Blend::Normal && (s.inside.is_empty() || s.opacity >= 1.0) { return self.solid(s, s.opacity, hidden, at) }
        self.push(s.opacity, s.blend);
        self.solid(s, 1.0, hidden, at);
        self.pop();
    }

    /// Draws a map. Tiles overlap, so what is seen through is seen through as one.
    fn whole_map(&mut self, s: &Shape, at: At) {
        if s.opacity <= 0.0 { return }
        let layer = s.opacity < 1.0 || s.blend != Blend::Normal;
        if layer { self.push(s.opacity, s.blend); }
        self.map(s, at);
        if layer { self.pop(); }
    }

    /// Draws what the clip of an instance shows at this moment.
    fn instance(&mut self, s: &Shape, at: At) {
        if at.living.is_some() {
            let Some(Shown { id, now, shape, clip, values, .. }) = at.node(s).filter(|n| n.shape.opacity > 0.0) else { return };
            let inner = At { values, living: at.living.map(|(l, _)| (l, id)), ..at };
            let (size, shapes) = inner.lay(clip, &shape, now, at.place.deep + 1);
            return self.contents(&shape, size, shapes, inner)
        }
        if s.opacity <= 0.0 { return }
        let Some(Open { size, values, shapes }) = play::open(s, at.library, at.place, at.values) else { return };
        self.contents(s, size, shapes, At { values: &values, ..at });
    }

    /// The same for something that a map shows: it plays from the clock of what holds the map, all of them in step.
    pub(crate) fn standing(&mut self, s: &Shape, clip: &Scene, at: At) {
        if s.opacity <= 0.0 || at.place.deep >= play::DEPTH { return }
        let values = settings::values(clip, s, &NONE);
        let now = play::beat(s, clip, play::Since::Always, &at.place.now.into()).now;
        let (size, shapes) = play::lay(clip, s, now, at.place.deep + 1, &values, false);
        self.contents(s, size, shapes, At { values: &values, living: None, ..at });
    }

    /// Draws an instance of a running game that is on no layer.
    pub(crate) fn shape_at(&mut self, s: &Shape, at: At) { self.placed(s, At { place: Place { layer: None, ..at.place }, ..at }); }

    /// Draws the shapes of a clip in the place of its instance. Films and games both come here.
    fn contents(&mut self, s: &Shape, size: [f32; 2], mut shapes: Vec<(Shape, Place)>, at: At) {
        let mut layer = s.blend != Blend::Normal || s.opacity < 1.0;
        // One plain shape has no overlaps, so it can be seen through without a layer. That is much cheaper.
        if s.blend == Blend::Normal && let [(one, _)] = shapes.as_mut_slice() && matches!(one.kind, Kind::Rect | Kind::Ellipse | Kind::Path | Kind::Text) && one.stroke.is_none() && one.inside.is_empty() && one.blend == Blend::Normal {
            one.opacity *= s.opacity;
            layer = false;
        }
        if layer { self.push(s.opacity, s.blend); }
        let before = (self.view, self.scale, self.tone);
        self.tint(s);
        self.enter(s.placing(size));
        self.layers(&shapes, at);
        (self.view, self.scale, self.tone) = before;
        if layer { self.pop(); }
    }

    /// Draws what the layers of a scene or clip show.
    fn layers(&mut self, shapes: &[(Shape, Place)], at: At) {
        for i in at.order(shapes.iter().map(|(s, place)| (s, *place))) { let (s, place) = &shapes[i]; self.placed(s, At { place: *place, ..at }); }
    }

    /// Goes on in the coordinates of something, given the way from there to where we are.
    pub(crate) fn enter(&mut self, place: Transform) {
        self.view = place.then(&self.view);
        self.scale = self.view.m11.hypot(self.view.m12).max(self.view.m21.hypot(self.view.m22));
    }

    /// Lays a shape's tone and tint over what follows.
    pub(crate) fn tint(&mut self, s: &Shape) {
        if let Some(t) = s.tone { self.tone = over(self.tone, t); }
        if let Some(c) = s.tint.as_deref().and_then(color).filter(|_| s.tinted > 0.0) {
            let k = 1.0 - s.tinted;
            self.tone = over(self.tone, [k, k, k, c[0] * s.tinted, c[1] * s.tinted, c[2] * s.tinted]);
        }
    }

    /// Draws a shape and what is inside it, without a layer of its own. Hidden, only instances inside are drawn.
    fn solid(&mut self, s: &Shape, opacity: f32, hidden: bool, at: At) {
        let before = (self.view, self.scale, self.tone);
        self.tint(s);
        let path = s.path();
        let text = s.kind == Kind::Text;
        let laid = if text { at.library.lay_with(s, at.values) } else { None };
        let tone = self.tone;
        let ink = |c: &Option<String>| c.as_deref().filter(|_| !hidden).and_then(color).map(|c| toned(c, tone, opacity));
        match s.kind {
            Kind::Art => if !hidden { self.art(s, opacity, at.library) },
            Kind::Pixels => if !hidden { self.picture(s, opacity, at.library) },
            Kind::Text => if let (Some(l), Some(c)) = (&laid, ink(&s.fill)) { self.letters(l, s, None, c); }
            _ => if let Some(c) = ink(&s.fill) { self.fill(&path, c); }
        }
        if !s.inside.is_empty() {
            let clips = s.kind != Kind::Group;
            if clips { self.clip(|p| if !text { p.fill(&path, [1.0; 4]) } else if let Some(l) = &laid { p.letters(l, s, None, [1.0; 4]) }); }
            self.enter(s.content());
            let shapes: Vec<Cow<Shape>> = s.inside.iter().filter_map(|s| tied(s, at.values)).collect();
            for i in at.order(shapes.iter().map(|s| (&**s, at.place))) { self.placed(&shapes[i], at); }
            (self.view, self.scale) = (before.0, before.1);
            if clips { self.unclip(); }
        }
        if s.kind != Kind::Art && let Some(c) = ink(&s.stroke).filter(|_| s.width > 0.0) {
            if !text { self.stroke(&path, s.width, c); } else if let Some(l) = &laid { self.letters(l, s, Some(s.width), c); }
        }
        self.tone = before.2;
    }

    /// A whole frame of a scene, without its background. Its settings are what its file says.
    pub fn scene(&mut self, scene: &Scene, frame: u32, library: &Library) {
        self.scene_at(scene, Now { frame, passed: frame.saturating_sub(1), fps: scene.fps }, library);
    }

    /// The same with other settings, which win over the scene's own. What does not fit is as if it were not there.
    pub fn scene_with(&mut self, scene: &Scene, frame: u32, library: &Library, set: &Values) {
        self.film(scene, Now { frame, passed: frame.saturating_sub(1), fps: scene.fps }, library, set);
    }

    /// The same as `scene` for one that has repeated: clips that are there all along go on where they were.
    pub fn scene_at(&mut self, scene: &Scene, now: Now, library: &Library) { self.film(scene, now, library, &NONE); }

    fn film(&mut self, scene: &Scene, now: Now, library: &Library, set: &Values) {
        let values = settings::of(scene, set);
        self.layers(&play::shown(scene, now, 0, scene.size, &values), At { place: Place::LOOSE, library, values: &values, living: None });
    }

    /// The same for the scene or clip that is being edited: with its layer called hit.
    pub fn edited(&mut self, scene: &Scene, now: Now, library: &Library) {
        let values = settings::of(scene, &NONE);
        self.layers(&play::edited(scene, now, &values), At { place: Place::LOOSE, library, values: &values, living: None });
    }

    /// A frame of a scene in a running game, which says what each instance shows. The scene itself is number 0.
    pub fn living(&mut self, living: &dyn Living, scene: &Scene, now: Now, values: &Values, library: &Library) {
        let at = At { place: Place::LOOSE, library, values, living: Some((living, 0)) };
        let whole = Shape::new("", Kind::Clip, 0.0, 0.0, scene.size[0], scene.size[1]);
        self.layers(&at.lay(scene, &whole, now, 0).1, at);
    }

    /// Draws the letters of a text, or their outline when it has a width.
    fn letters(&mut self, laid: &Arc<Laid>, s: &Shape, width: Option<f32>, color: [f32; 4]) {
        let place = s.upright();
        // Slanted, the line around the letters is not: it is made after that.
        if let Some(w) = width && s.skew != 0.0 { return self.stroke(&laid.around().clone().transformed(&place), w, color) }
        if self.scale <= 0.0 { return }
        let step = self.scale.log2().ceil().clamp(-20.0, 20.0) as i8;
        let key = (Arc::as_ptr(laid) as usize, step, width.map(f32::to_bits));
        let mesh = match self.letters.get(&key) {
            Some((_, m)) => m.clone(),
            None => {
                let (tolerance, mut out) = (0.15 / (step as f32).exp2(), VertexBuffers::new());
                // The outlines of a font may lie over each other, so what is inside any of them is filled.
                let _ = match width {
                    None => self.fill.tessellate_path(&laid.path, &FillOptions::tolerance(tolerance).with_fill_rule(FillRule::NonZero), &mut BuffersBuilder::new(&mut out, |v: FillVertex| v.position())),
                    Some(w) => self.stroke.tessellate_path(laid.around(), &round(tolerance).with_line_width(w), &mut BuffersBuilder::new(&mut out, |v: StrokeVertex| v.position())),
                };
                let mesh = Arc::new(out);
                if self.letters.len() >= KEEP { self.letters.clear(); }
                self.letters.insert(key, (laid.clone(), mesh.clone()));
                mesh
            }
        };
        let (first, place) = (self.mesh.vertices.len() as u32, place.then(&self.view));
        self.mesh.vertices.extend(mesh.vertices.iter().map(|p| Vertex { pos: place.transform_point(*p).to_array(), color, grad: [0.0; 3] }));
        self.mesh.indices.extend(mesh.indices.iter().map(|i| i + first));
    }

    /// Its place among the pictures that the steps use.
    pub(crate) fn picture_number(&mut self, p: &Arc<Picture>) -> usize { self.pictures.iter().position(|o| Arc::ptr_eq(o, p)).unwrap_or_else(|| { self.pictures.push(p.clone()); self.pictures.len() - 1 }) }

    fn picture(&mut self, s: &Shape, opacity: f32, library: &Library) {
        let Some(p) = s.src.as_ref().and_then(|n| library.pictures.get(n)) else { return };
        self.finish();
        let picture = self.picture_number(p);
        let place = s.placing([1.0, 1.0]).then(&self.view);
        let first = self.mesh.vertices.len() as u32;
        self.mesh.vertices.extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[u, v]| Vertex { pos: place.transform_point(point(u, v)).to_array(), color: [1.0; 4], grad: [u, v, 0.0] }));
        self.mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first));
        let range = self.fresh();
        self.steps.push(Step::Picture { range, picture, crisp: s.crisp, opacity, tone: self.tone });
    }

    pub(crate) fn art(&mut self, s: &Shape, opacity: f32, library: &Library) {
        let Some((src, art)) = s.src.as_ref().and_then(|n| library.art.get_key_value(n)) else { return };
        let to = s.to.as_ref().and_then(|n| library.art.get_key_value(n));
        let mix = (s.mix * 512.0).round() / 512.0;
        let size = to.map_or(art.size, |(_, b)| std::array::from_fn(|i| art.size[i] + (b.size[i] - art.size[i]) * mix));
        let place = s.placing(size).then(&self.view);
        let zoom = (s.w / size[0].max(1e-6)).abs().max((s.h / size[1].max(1e-6)).abs()) * self.scale;
        if zoom <= 0.0 { return }
        // Curves are cut finely enough for this size; the next step up is cut again.
        let step = zoom.log2().ceil().clamp(-20.0, 20.0) as i8;
        let mesh = self.cut_for(src, art, to, mix, step);
        let tone = self.tone;
        let ink = |c| toned(c, tone, opacity);
        let looks: Vec<([f32; 4], Option<(Transform, bool, f32)>)> = mesh.paints.iter().map(|p| match p {
            Paint::Solid(c) => (ink(*c), None),
            Paint::Gradient(g) => {
                let stops: Vec<_> = g.stops.iter().map(|(at, c)| (*at, ink(*c))).collect();
                ([1.0; 4], Some((g.place, g.radial, self.ramp(&stops) as f32 + 1.0)))
            }
        }).collect();
        let first = self.mesh.vertices.len() as u32;
        let hair = self.hair;
        self.mesh.vertices.extend(mesh.points.iter().map(|d| {
            let (color, grad) = &looks[d.paint as usize];
            let mut pos = place.transform_point(d.at);
            if d.push != Vector::zero() { let v = place.transform_vector(d.push); if v.length() > 1e-6 { pos += v.normalize() * hair; } }
            let grad = grad.map_or([0.0; 3], |(g, radial, row)| { let p = g.transform_point(d.at); [p.x, p.y, if radial { -row } else { row }] });
            Vertex { pos: pos.to_array(), color: *color, grad }
        }));
        self.mesh.indices.extend(mesh.indices.iter().map(|i| i + first));
    }

    /// Art as triangles for a step of zoom, from what is kept or cut now.
    pub(crate) fn cut_for(&mut self, src: &str, art: &Arc<Art>, to: Option<(&String, &Arc<Art>)>, mix: f32, step: i8) -> Arc<Mesh> {
        let key = (src.to_owned(), to.map(|t| t.0.clone()), (mix * 512.0) as u16, step);
        // A changed file is a new Art, and is cut again.
        if let Some(m) = self.art.get(&key).filter(|m| Arc::ptr_eq(&m.of, art)) { return m.clone() }
        if self.art.len() >= KEEP { self.art.clear(); }
        let tolerance = 0.2 / (step as f32).exp2();
        let m = Arc::new(match to { Some((_, b)) => self.cut(art, &art.mix(b, mix), tolerance), None => self.cut(art, art, tolerance) });
        self.art.insert(key, m.clone());
        m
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
    pub(crate) fn ramp(&mut self, stops: &[(f32, [f32; 4])]) -> usize {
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

/// A colour as it is drawn. Kept between 0 and 1 only here, at the end.
pub(crate) fn toned(c: [f32; 4], tone: [f32; 6], opacity: f32) -> [f32; 4] {
    std::array::from_fn(|i| if i < 3 { (c[i] * tone[i] + tone[i + 3]).clamp(0.0, 1.0) } else { c[3] * opacity })
}

fn round(tolerance: f32) -> StrokeOptions { StrokeOptions::tolerance(tolerance).with_line_cap(LineCap::Round).with_line_join(LineJoin::Round) }
