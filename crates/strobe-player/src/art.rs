//! Drawings kept as SVG files. Reads the part of SVG that flat vector art needs:
//! paths, fills, outlines and gradients.
use crate::format::{Scene, color};
use crate::picture::Picture;
use lyon::algorithms::hit_test::hit_test_path;
use lyon::math::{Point, Transform, point};
use lyon::path::{Event, FillRule, Path};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use strobe_map::{Map, TileSet};
use crate::format::Shape;
use crate::settings::Values;
use crate::text::{self, Fonts, Laid, Styles};
use crate::words::{Names, filled};

/// The files a scene and its clips use, by the name the scene gives them.
#[derive(Clone, Default)]
pub struct Library { pub art: HashMap<String, Arc<Art>>, pub pictures: HashMap<String, Arc<Picture>>, pub clips: HashMap<String, Arc<Scene>>,
    pub maps: HashMap<String, Arc<Map>>, pub tiles: HashMap<String, Arc<TileSet>>,
    pub styles: Styles,
    /// The project's named values, which any text can show.
    pub names: Names,
    /// Copies of a library have the same fonts, and what one has laid out is there for all.
    pub fonts: Arc<Mutex<Fonts>> }

impl Library {
    pub fn fonts(&self) -> MutexGuard<'_, Fonts> { self.fonts.lock().unwrap_or_else(|e| e.into_inner()) }

    /// The words of a text that is in no scene or clip as outlines. None: there is nothing to draw it with.
    pub fn lay(&self, s: &Shape) -> Option<Arc<Laid>> { self.lay_with(s, &Values::new()) }

    /// The same, with the settings of what the text is in. The words that are kept are the finished ones.
    pub fn lay_with(&self, s: &Shape, values: &Values) -> Option<Arc<Laid>> {
        let mut look = text::look(&self.styles, s);
        let mut fonts = self.fonts();
        // Without its own font it is written in the usual one.
        if !look.font.as_ref().is_some_and(|f| fonts.has(f)) { look.font = self.styles.find(text::USUAL).and_then(|s| s.letters.font.clone()); }
        if !look.fonts().any(|f| fonts.has(f)) { return None }
        Some(fonts.lay(&filled(s.text.as_deref()?, values, &self.names), &look, s.fit, [s.w, s.h]))
    }

    /// Takes over the styles, named values and fonts of another one, where it has none.
    pub fn letters_from(&mut self, other: &Library) {
        if Arc::ptr_eq(&self.fonts, &other.fonts) { return }
        if self.styles.list.is_empty() { self.styles = other.styles.clone(); }
        if self.names.is_empty() { self.names = other.names.clone(); }
        let theirs: Vec<_> = other.fonts().files().map(|(p, b)| (p.to_owned(), b.clone())).collect();
        let mut fonts = self.fonts();
        for (path, bytes) in theirs { if !fonts.has(&path) { fonts.add(&path, bytes); } }
    }
}

#[derive(Clone, Debug)]
pub struct Art { pub size: [f32; 2], pub parts: Vec<Part> }

#[derive(Clone, Debug)]
pub struct Part { pub path: Path, pub fill: Option<Paint>, pub rule: FillRule, pub stroke: Option<Stroke> }

#[derive(Clone, Debug)]
pub struct Stroke { pub paint: Paint, pub width: f32,
    /// Always the same width on screen, however large the art is shown.
    pub hairline: bool }

#[derive(Clone, Debug, PartialEq)]
pub enum Paint { Solid([f32; 4]), Gradient(Gradient) }

#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub radial: bool,
    /// From the art to the gradient: across 0 to 1, or out from the middle to 1.
    pub place: Transform,
    pub stops: Vec<(f32, [f32; 4])>,
}

impl Art {
    pub fn parse(text: &str) -> Result<Art, String> {
        let doc = roxmltree::Document::parse(text).map_err(|e| format!("The drawing could not be read: {e}"))?;
        let root = doc.root_element();
        let view = root.attribute("viewBox").map(numbers).filter(|v| v.len() == 4 && v[2] > 0.0 && v[3] > 0.0).ok_or("The drawing has no viewBox.")?;
        let home = Transform::translation(-view[0], -view[1]);
        let mut gradients = HashMap::new();
        for n in root.descendants().filter(|n| matches!(n.tag_name().name(), "linearGradient" | "radialGradient")) {
            if let Some(id) = n.attribute("id") { gradients.insert(id.to_owned(), gradient(n, &home)?); }
        }
        let paint = |n: roxmltree::Node, name: &str, or: Option<&str>| -> Result<Option<Paint>, String> {
            let Some(v) = n.attribute(name).or(or) else { return Ok(None) };
            if v == "none" { return Ok(None) }
            if let Some(id) = v.strip_prefix("url(#").and_then(|v| v.strip_suffix(')')) {
                return gradients.get(id).cloned().map(|g| Some(Paint::Gradient(g))).ok_or(format!("The drawing has no gradient \"{id}\"."))
            }
            color(v).map(|c| Some(Paint::Solid(c))).ok_or(format!("The drawing uses the colour \"{v}\". Only colours like #ff8800 are read."))
        };
        let mut parts = vec![];
        for n in root.descendants().filter(|n| n.tag_name().name() == "path") {
            let mut b = Path::builder();
            let d = n.attribute("d").unwrap_or("");
            lyon_extra::parser::PathParser::new().parse(&lyon_extra::parser::ParserOptions::DEFAULT, &mut lyon_extra::parser::Source::new(d.chars()), &mut b).map_err(|e| format!("The drawing has a broken path: {e}"))?;
            let hairline = n.attribute("vector-effect") == Some("non-scaling-stroke");
            let width = n.attribute("stroke-width").and_then(|w| w.parse().ok()).unwrap_or(1.0);
            parts.push(Part {
                path: b.build().transformed(&home),
                fill: paint(n, "fill", Some("#000000"))?,
                rule: if n.attribute("fill-rule") == Some("evenodd") { FillRule::EvenOdd } else { FillRule::NonZero },
                stroke: paint(n, "stroke", None)?.map(|paint| Stroke { paint, width, hairline }),
            });
        }
        Ok(Art { size: [view[2], view[3]], parts })
    }

    /// Whether two drawings are the same lines at two moments, so one can turn into the other.
    pub fn matches(&self, b: &Art) -> bool {
        let kind = |e: Event<Point, Point>| match e { Event::Begin { .. } => 0, Event::Line { .. } => 1, Event::Quadratic { .. } => 2, Event::Cubic { .. } => 3, Event::End { close, .. } => 4 + close as u8 };
        self.parts.len() == b.parts.len() && self.parts.iter().zip(&b.parts).all(|(a, b)| a.fill.is_some() == b.fill.is_some() && a.stroke.is_some() == b.stroke.is_some() && a.path.iter().map(kind).eq(b.path.iter().map(kind)))
    }

    /// The drawing part of the way to another one that matches it.
    pub fn mix(&self, b: &Art, t: f32) -> Art {
        if !self.matches(b) { return if t < 0.5 { self.clone() } else { b.clone() } }
        let parts = self.parts.iter().zip(&b.parts).map(|(a, b)| {
            let mut out = Path::builder();
            for (p, q) in a.path.iter().zip(b.path.iter()) {
                match (p, q) {
                    (Event::Begin { at: a }, Event::Begin { at: b }) => { out.begin(a.lerp(b, t)); }
                    (Event::Line { to: a, .. }, Event::Line { to: b, .. }) => { out.line_to(a.lerp(b, t)); }
                    (Event::Quadratic { ctrl: c, to: a, .. }, Event::Quadratic { ctrl: d, to: b, .. }) => { out.quadratic_bezier_to(c.lerp(d, t), a.lerp(b, t)); }
                    (Event::Cubic { ctrl1: c, ctrl2: e, to: a, .. }, Event::Cubic { ctrl1: d, ctrl2: f, to: b, .. }) => { out.cubic_bezier_to(c.lerp(d, t), e.lerp(f, t), a.lerp(b, t)); }
                    (Event::End { close, .. }, _) => out.end(close),
                    _ => {}
                }
            }
            Part {
                path: out.build(), rule: a.rule,
                fill: a.fill.as_ref().zip(b.fill.as_ref()).map(|(a, b)| a.mix(b, t)),
                stroke: a.stroke.as_ref().zip(b.stroke.as_ref()).map(|(a, b)| Stroke { paint: a.paint.mix(&b.paint, t), width: a.width + (b.width - a.width) * t, hairline: a.hairline && b.hairline }),
            }
        }).collect();
        Art { size: std::array::from_fn(|i| self.size[i] + (b.size[i] - self.size[i]) * t), parts }
    }

    /// Whether a point of the art is painted.
    pub fn hit(&self, p: [f32; 2], slack: f32) -> bool {
        let p = point(p[0], p[1]);
        self.parts.iter().any(|a| (a.fill.is_some() && hit_test_path(&p, a.path.iter(), a.rule, 0.5)) || a.stroke.as_ref().is_some_and(|s| near(&a.path, p, s.width / 2.0 + slack)))
    }
}

fn near(path: &Path, p: Point, by: f32) -> bool {
    use lyon::path::iterator::PathIterator;
    path.iter().flattened(0.5).any(|e| match e {
        Event::Line { from, to } => lyon::geom::LineSegment { from, to }.distance_to_point(p) <= by,
        Event::End { last, first, close: true } => lyon::geom::LineSegment { from: last, to: first }.distance_to_point(p) <= by,
        _ => false,
    })
}

impl Paint {
    fn mix(&self, b: &Paint, t: f32) -> Paint {
        let blend = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        match (self, b) {
            (Paint::Solid(a), Paint::Solid(b)) => Paint::Solid(blend(*a, *b)),
            (Paint::Gradient(a), Paint::Gradient(b)) if a.stops.len() == b.stops.len() => {
                // Mixed the way round people place it, from the gradient to the art.
                let place = match (a.place.inverse(), b.place.inverse()) {
                    (Some(p), Some(q)) => { let (p, q) = (p.to_array(), q.to_array()); Transform::from_array(std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t)).inverse().unwrap_or(a.place) }
                    _ => a.place,
                };
                Paint::Gradient(Gradient { radial: a.radial, place, stops: a.stops.iter().zip(&b.stops).map(|(a, b)| (a.0 + (b.0 - a.0) * t, blend(a.1, b.1))).collect() })
            }
            _ => if t < 0.5 { self.clone() } else { b.clone() },
        }
    }
}

fn numbers(s: &str) -> Vec<f32> { s.split([' ', ',']).filter_map(|n| n.trim().parse().ok()).collect() }

fn gradient(n: roxmltree::Node, home: &Transform) -> Result<Gradient, String> {
    if n.attribute("gradientUnits") != Some("userSpaceOnUse") { return Err("Only gradients with gradientUnits=\"userSpaceOnUse\" are read.".into()) }
    let v = |name: &str| n.attribute(name).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    let radial = n.tag_name().name() == "radialGradient";
    // The unit gradient in the gradient's own coordinates.
    let unit = if radial { let r = v("r").max(1e-6); Transform::new(r, 0.0, 0.0, r, v("cx"), v("cy")) }
        else { let (x, y) = (v("x2") - v("x1"), v("y2") - v("y1")); Transform::new(x, y, -y, x, v("x1"), v("y1")) };
    let own = match n.attribute("gradientTransform") {
        Some(t) => { let m = numbers(t.trim().strip_prefix("matrix(").and_then(|t| t.strip_suffix(')')).ok_or("Only matrix() gradient transforms are read.")?); if m.len() != 6 { return Err("A gradient's matrix needs 6 numbers.".into()) } Transform::new(m[0], m[1], m[2], m[3], m[4], m[5]) }
        None => Transform::identity(),
    };
    // A gradient squeezed flat has no way back; it paints its last colour.
    let place = unit.then(&own).then(home).inverse().unwrap_or(Transform::new(0.0, 0.0, 0.0, 0.0, 1.0, 0.0));
    let stops: Vec<_> = n.children().filter(|s| s.tag_name().name() == "stop").filter_map(|s| {
        let mut c = color(s.attribute("stop-color")?)?;
        c[3] *= s.attribute("stop-opacity").and_then(|o| o.parse().ok()).unwrap_or(1.0);
        Some((s.attribute("offset")?.parse::<f32>().ok()?.clamp(0.0, 1.0), c))
    }).collect();
    if stops.is_empty() { return Err("A gradient has no colours.".into()) }
    Ok(Gradient { radial, place, stops })
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -10 20 20"><defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="-10" y1="0" x2="10" y2="0"><stop offset="0" stop-color="#000000"/><stop offset="1" stop-color="#ffffff" stop-opacity="0.5"/></linearGradient></defs><path d="M-10 -10L10 -10L10 10L-10 10Z" fill="url(#g)"/></svg>"##;

    #[test]
    fn reads_art_and_its_gradients() {
        let a = Art::parse(BOX).unwrap();
        assert_eq!((a.size, a.parts.len()), ([20.0, 20.0], 1));
        assert!(a.hit([5.0, 5.0], 0.0) && !a.hit([25.0, 5.0], 0.0));
        let Some(Paint::Gradient(g)) = &a.parts[0].fill else { panic!() };
        assert!((g.place.transform_point(point(15.0, 3.0)).x - 0.75).abs() < 1e-4);
        assert_eq!(g.stops[1].1[3], 0.5);
    }

    #[test]
    fn matching_art_turns_into_the_other() {
        let (a, b) = (Art::parse(BOX).unwrap(), Art::parse(&BOX.replace("10 10L", "30 10L").replace("0 0 20", "0 0 40")).unwrap());
        assert!(a.matches(&b));
        assert!(a.mix(&b, 0.5).hit([24.0, 19.0], 0.0) && !a.hit([24.0, 19.0], 0.0));
    }

    #[test]
    fn mistakes_are_explained() {
        assert!(Art::parse(&BOX.replace("url(#g)", "red")).unwrap_err().contains("#ff8800"));
        assert!(Art::parse(&BOX.replace("viewBox", "box")).unwrap_err().contains("viewBox"));
    }
}
