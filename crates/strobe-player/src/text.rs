//! Text: the styles of a project, and words as outlines. It lays them out itself, from the font files of the project
//! only, so that the editor, videos and the web show the same.
use crate::format::Shape;
use crate::merge::merged;
use lyon::path::Path;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};
use strobe_map::Bad;

/// The style of a text that names none, and of one whose style is not there.
pub const USUAL: &str = "Text";
const VERSION: u64 = 1;
/// How many texts are kept laid out.
const KEEP: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align { #[default] Left, Center, Right }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Valign { #[default] Top, Middle, Bottom }

/// What happens to words that are wider than their box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    /// They go on in the next line.
    #[default] Wrap,
    /// They never wrap. The box only says from where they go on.
    Line,
    /// They never wrap, and get smaller until they fit.
    Shrink }

/// Characters that a finished game keeps for text that can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Set { Numbers, Basic, Latin, Greek, Cyrillic }

/// How letters look: in a style, or changed for one shape only.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Letters {
    /// The font's file, from the project's folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// In units of the scene.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    /// The height of a line, as a part of the size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<f32>,
    /// Extra room between letters, in units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spacing: Option<f32>,
    /// 1 to 1000, for fonts that have a range. None: the font's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valign: Option<Valign>,
    /// More fonts, tried in this order for characters that the first one lacks.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
}

pub(crate) const SIZE: f32 = 24.0;
const LINE: f32 = 1.2;

impl Letters {
    /// Every font file it names.
    pub fn fonts(&self) -> impl Iterator<Item = &str> { self.font.iter().chain(&self.also).map(String::as_str) }

    /// The field that is wrong, and what to do about it.
    pub(crate) fn check(&self) -> Result<(), (&'static str, String)> {
        let within = |name, n: Option<f32>, from: f32, to: f32| match n { Some(n) if !(from..=to).contains(&n) => Err((name, format!("\"{name}\" goes from {from} to {to}"))), _ => Ok(()) };
        if self.size.is_some_and(|n| n.is_nan() || n <= 0.0) { return Err(("size", "\"size\" has to be above 0".into())) }
        within("size", self.size, 0.0, 10_000.0)?;
        within("line", self.line, 0.0, 100.0)?;
        within("spacing", self.spacing, -10_000.0, 10_000.0)?;
        within("weight", self.weight, 1.0, 1000.0)?;
        for (name, path) in self.font.iter().map(|f| ("font", f)).chain(self.also.iter().map(|f| ("also", f))) {
            if path.is_empty() || path.contains(['\\', ':']) || path.split('/').any(|p| matches!(p, "" | "." | "..")) { return Err((name, format!("\"{path}\" is not a file in the project. Write its path from the project's folder, such as fonts/Inter.ttf"))) }
        }
        Ok(())
    }

    /// These, and where they say nothing the others.
    fn over(&self, under: &Letters) -> Letters {
        Letters {
            font: self.font.clone().or_else(|| under.font.clone()), size: self.size.or(under.size), line: self.line.or(under.line), spacing: self.spacing.or(under.spacing), weight: self.weight.or(under.weight),
            align: self.align.or(under.align), valign: self.valign.or(under.valign), also: if self.also.is_empty() { under.also.clone() } else { self.also.clone() },
        }
    }

    /// Its numbers as they stand in a file.
    pub(crate) fn rounded(&self) -> Letters {
        let r = |n: f32| (n * 1000.0).round() / 1000.0;
        Letters { size: self.size.map(|n| r(n).max(0.001)), line: self.line.map(r), spacing: self.spacing.map(r), weight: self.weight.map(r), ..self.clone() }
    }
}

/// A look with a name, for all texts that use it.
#[derive(Clone, Debug, PartialEq)]
pub struct Style { pub name: String, pub letters: Letters, pub sets: Vec<Set>, pub chars: String }

/// All text styles of a project: fonts/styles.yaml.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Styles { pub list: Vec<Style> }

impl Styles {
    /// Reads what stands in the file. A mistake comes with the names that lead to it; in a list, that is the number from 0.
    pub fn parse(value: &Value) -> Result<Styles, Bad> {
        let bad = |at: &[&str], says: String| Bad { at: at.iter().map(|s| s.to_string()).collect(), says };
        let Some(file) = value.as_object() else { return Err(bad(&[], "This needs \"strobe: 1\" and a list \"styles\".".into())) };
        if let Some(name) = file.keys().find(|k| !matches!(k.as_str(), "strobe" | "styles")) { return Err(bad(&[name], format!("There is no \"{name}\" here, only strobe and styles."))) }
        match &file.get("strobe") {
            None => return Err(bad(&[], format!("\"strobe: {VERSION}\" is missing."))),
            Some(v) if v.as_u64() == Some(VERSION) => {}
            Some(v) => return Err(bad(&["strobe"], format!("This file uses format {v}, and this version of Strobe reads format {VERSION}."))),
        }
        let list = file.get("styles").and_then(Value::as_array).ok_or_else(|| bad(&["styles"], "\"styles\" has to be a list, with \"- \" before each style.".into()))?;
        let mut out = vec![];
        for (i, style) in list.iter().enumerate() {
            let i = i.to_string();
            let Some(mut fields) = style.as_object().cloned() else { return Err(bad(&["styles", &i], "A style is written as {name: Title, size: 46}.".into())) };
            let name = match fields.remove("name") { Some(Value::String(s)) if !s.trim().is_empty() => s, _ => return Err(bad(&["styles", &i], "A style needs a name.".into())) };
            let wrong = |field: &str, says: String| bad(&["styles", &i, field], format!("The style {name}: {says}."));
            let sets = fields.remove("sets").map_or(Ok(vec![]), serde_json::from_value).map_err(|e| wrong("sets", format!("\"sets\" is a list of numbers, basic, latin, greek and cyrillic ({e})")))?;
            let chars = match fields.remove("chars") { None => String::new(), Some(Value::String(s)) => s, Some(_) => return Err(wrong("chars", "\"chars\" takes text, in quotes when it looks like a number".into())) };
            // Each by itself, so that a mistake can be said of the right one.
            for (field, v) in &fields { if let Err(e) = Letters::deserialize(json!({ field: v })) { return Err(wrong(field, format!("\"{field}\": {e}"))) } }
            let letters = Letters::deserialize(Value::Object(fields)).map_err(|e| wrong("name", e.to_string()))?;
            letters.check().map_err(|(field, says)| wrong(field, says))?;
            out.push(Style { name, letters, sets, chars });
        }
        Ok(Styles { list: out })
    }

    /// What can be read and is wrong all the same: two styles with one name. The first one counts.
    pub fn check(&self) -> Vec<Bad> {
        self.list.iter().enumerate().filter(|(i, s)| self.list[..*i].iter().any(|o| o.name == s.name))
            .map(|(i, s)| Bad { at: vec!["styles".into(), i.to_string()], says: format!("Two styles are called {}. Give one another name.", s.name) }).collect()
    }

    /// As JSON, a line for each style.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = self.list.iter().map(|s| {
            let mut out = format!("  {{\"name\":{}", json!(s.name));
            let letters = serde_json::to_string(&s.letters.rounded()).unwrap_or_default();
            let mut more = |text: &str| if !text.is_empty() { out.push(','); out += text; };
            more(letters.trim_start_matches('{').trim_end_matches('}'));
            if !s.sets.is_empty() { more(&format!("\"sets\":{}", serde_json::to_string(&s.sets).unwrap_or_default())); }
            if !s.chars.is_empty() { more(&format!("\"chars\":{}", json!(s.chars))); }
            out + "}"
        }).collect();
        format!("{{\n\"strobe\": {VERSION},\n\"styles\": [\n{}]\n}}\n", lines.join(",\n"))
    }

    pub fn find(&self, name: &str) -> Option<&Style> { self.list.iter().find(|s| s.name == name) }
}

/// The style of a shape, then the shape's own letters on top, then what is usual. No font: there is nothing to draw with.
pub fn look(styles: &Styles, shape: &Shape) -> Letters {
    let usual = styles.find(USUAL);
    let mut under = shape.style.as_deref().and_then(|n| styles.find(n)).or(usual).map_or_else(Letters::default, |s| s.letters.clone());
    if under.font.is_none() { under.font = usual.and_then(|s| s.letters.font.clone()); }
    let (size, spacing) = (under.size.unwrap_or(SIZE), under.spacing.unwrap_or(0.0));
    let mut out = match &shape.letters { Some(l) => l.over(&under), None => under };
    // On the way between a key that has its own and one that has the style's.
    let toward = |n: Option<f32>, to: f32, k: f32| n.map_or(to, |n| n + (to - n) * k);
    out.size = Some(toward(out.size, size, shape.styleward[0]));
    out.spacing = Some(toward(out.spacing, spacing, shape.styleward[1]));
    out.line = out.line.or(Some(LINE));
    out.align = out.align.or(Some(Align::Left));
    out.valign = out.valign.or(Some(Valign::Top));
    out
}

/// A line of a text that is laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The bytes of the words that stand on it.
    pub range: std::ops::Range<usize>,
    /// Its left and top, width and height, from the corner of the shape's box.
    pub bounds: [f32; 4],
    /// How far down the letters stand.
    pub base: f32 }

/// Words as outlines.
#[derive(Clone, Debug)]
pub struct Laid {
    /// From the top left corner of the shape's box, to be filled with the non-zero rule.
    pub path: Path,
    /// The left and top of all lines together, their width and height, from the same corner.
    pub bounds: [f32; 4],
    /// The size of the letters, which is another one when they were made to fit.
    pub size: f32,
    pub lines: Vec<Line>,
    /// Characters that none of the fonts has, each once.
    pub missing: Vec<char>,
    /// How many outlines each letter has, and the path to draw a line along, once that was asked for.
    parts: Vec<usize>, around: OnceLock<Path> }

impl Laid {
    fn nothing(size: f32) -> Laid { Laid { path: Path::new(), bounds: [0.0; 4], size, lines: vec![], missing: vec![], parts: vec![], around: OnceLock::new() } }

    /// The same letters for a line around them: one that is put together from parts has none between these.
    pub fn around(&self) -> &Path { self.around.get_or_init(|| merged(&self.path, &self.parts, self.size / 2000.0)) }
}

/// What a text was laid out from.
#[derive(PartialEq)]
struct Key { words: String, look: Letters, fit: Fit, size: [f32; 2] }

struct Kept { key: Key, laid: Arc<Laid>, used: u64 }

/// The project's fonts and what was laid out before.
#[derive(Default)]
pub struct Fonts { files: HashMap<String, Arc<[u8]>>, kept: HashMap<u64, Kept>, turn: u64,
    #[cfg(feature = "text")]
    engine: engine::Engine }

impl std::fmt::Debug for Fonts { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.debug_set().entries(self.files.keys()).finish() } }

impl Fonts {
    /// Takes in a font file, in place of one with the same path. False when the bytes are no font.
    pub fn add(&mut self, path: &str, bytes: Arc<[u8]>) -> bool {
        if self.files.get(path).is_some_and(|b| Arc::ptr_eq(b, &bytes)) { return true }
        self.remove(path);
        #[cfg(feature = "text")]
        if !self.engine.add(path, bytes.clone()) { return false }
        self.files.insert(path.into(), bytes);
        // What had to do without it is laid out again.
        self.kept.clear();
        true
    }

    pub fn remove(&mut self, path: &str) {
        if self.files.remove(path).is_none() { return }
        self.kept.clear();
        #[cfg(feature = "text")]
        {
            self.engine = engine::Engine::default();
            for (path, bytes) in &self.files { self.engine.add(path, bytes.clone()); }
        }
    }

    /// Forgets the files that are not asked for.
    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        let gone: Vec<String> = self.files.keys().filter(|p| !keep(p)).cloned().collect();
        for path in gone { self.remove(&path); }
    }

    pub fn has(&self, path: &str) -> bool { self.files.contains_key(path) }

    /// Each file with its bytes.
    pub fn files(&self) -> impl Iterator<Item = (&str, &Arc<[u8]>)> { self.files.iter().map(|(p, b)| (p.as_str(), b)) }

    /// Words in a look, for a box of this size. The same again costs nothing.
    pub fn lay(&mut self, words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> Arc<Laid> {
        let hash = hash(words, look, fit, size);
        self.turn += 1;
        if let Some(k) = self.kept.get_mut(&hash) && (k.key.words.as_str(), &k.key.look, k.key.fit, k.key.size) == (words, look, fit, size) {
            k.used = self.turn;
            return k.laid.clone()
        }
        let laid = Arc::new(self.fresh(words, look, fit, size));
        if self.kept.len() >= KEEP {
            let mut used: Vec<u64> = self.kept.values().map(|k| k.used).collect();
            let half = used.len() / 2;
            let middle = *used.select_nth_unstable(half).1;
            self.kept.retain(|_, k| k.used >= middle);
        }
        self.kept.insert(hash, Kept { key: Key { words: words.into(), look: look.clone(), fit, size }, laid: laid.clone(), used: self.turn });
        laid
    }

    #[cfg(not(feature = "text"))]
    fn fresh(&mut self, _: &str, look: &Letters, _: Fit, _: [f32; 2]) -> Laid { Laid::nothing(look.size.unwrap_or(SIZE)) }

    #[cfg(feature = "text")]
    fn fresh(&mut self, words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> Laid {
        let fonts: Vec<&str> = look.fonts().filter(|f| self.files.contains_key(*f)).collect();
        let high = look.size.unwrap_or(SIZE);
        if fonts.is_empty() || words.is_empty() || !(high > 0.0 && high.is_finite()) || !size.iter().all(|n| n.is_finite()) { return Laid::nothing(high) }
        let laid = self.engine.lay(words, look, &fonts, fit, size, high);
        if fit != Fit::Shrink { return laid }
        let [_, _, w, h] = laid.bounds;
        let k = [size[0] / w, size[1] / h].into_iter().filter(|k| k.is_finite()).fold(1.0, f32::min);
        if k >= 1.0 { laid } else if high * k < 1e-3 { Laid::nothing(high * k) } else { self.engine.lay(words, look, &fonts, fit, size, high * k) }
    }
}

fn hash(words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> u64 {
    let mut h = DefaultHasher::new();
    (words, &look.font, &look.also, look.align, look.valign, fit, size.map(f32::to_bits)).hash(&mut h);
    [look.size, look.line, look.spacing, look.weight].map(|n| n.map(f32::to_bits)).hash(&mut h);
    h.finish()
}

#[cfg(feature = "text")]
mod engine {
    use super::*;
    use lyon::math::{Box2D, point};
    use lyon::path::{Winding, path::Builder};
    use parley::fontique::{Blob, Collection, CollectionOptions, FontInfoOverride, SourceCache};
    use parley::{Alignment, AlignmentOptions, FontContext, FontFamily, FontFamilyName, FontWeight, LayoutContext, LineHeight, OverflowWrap, PositionedLayoutItem, StyleProperty};
    use skrifa::instance::{LocationRef, NormalizedCoord, Size};
    use skrifa::outline::{DrawSettings, OutlinePen};
    use skrifa::{FontRef, GlyphId, MetadataProvider};
    use std::borrow::Cow;

    pub struct Engine { fonts: FontContext, layout: LayoutContext<()>,
        /// The weight that each file has by itself.
        weights: HashMap<String, FontWeight> }

    impl Default for Engine {
        fn default() -> Self {
            // Never a font of the computer: it would look different elsewhere.
            let collection = Collection::new(CollectionOptions { shared: false, system_fonts: false });
            Engine { fonts: FontContext { collection, source_cache: SourceCache::default() }, layout: LayoutContext::new(), weights: HashMap::new() }
        }
    }

    /// A glyph's outline goes into the path: larger y is up in a font, and down here.
    struct Pen<'a> { to: &'a mut Builder, at: [f32; 2], open: bool, parts: usize }
    impl Pen<'_> { fn p(&self, x: f32, y: f32) -> lyon::math::Point { point(self.at[0] + x, self.at[1] - y) } }
    impl OutlinePen for Pen<'_> {
        fn move_to(&mut self, x: f32, y: f32) { self.close(); let p = self.p(x, y); self.to.begin(p); self.open = true; self.parts += 1; }
        fn line_to(&mut self, x: f32, y: f32) { let p = self.p(x, y); self.to.line_to(p); }
        fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) { let (c, p) = (self.p(cx, cy), self.p(x, y)); self.to.quadratic_bezier_to(c, p); }
        fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) { let (a, b, p) = (self.p(ax, ay), self.p(bx, by), self.p(x, y)); self.to.cubic_bezier_to(a, b, p); }
        fn close(&mut self) { if std::mem::take(&mut self.open) { self.to.end(true); } }
    }

    impl Engine {
        pub fn add(&mut self, path: &str, bytes: Arc<[u8]>) -> bool {
            // Asked for by its path, two files of one family never mix.
            let made = self.fonts.collection.register_fonts(Blob::new(Arc::new(bytes)), Some(FontInfoOverride { family_name: Some(path), ..Default::default() }));
            let Some(info) = made.iter().flat_map(|(_, fonts)| fonts).next() else { return false };
            self.weights.insert(path.into(), info.weight());
            true
        }

        pub fn lay(&mut self, words: &str, look: &Letters, fonts: &[&str], fit: Fit, size: [f32; 2], high: f32) -> Laid {
            let stack: Vec<FontFamilyName> = fonts.iter().map(|f| FontFamilyName::Named(Cow::Borrowed(*f))).collect();
            let own = fonts.first().and_then(|f| self.weights.get(*f)).copied().unwrap_or(FontWeight::NORMAL);
            // Without rounding, slow moves stay smooth.
            let mut b = self.layout.ranged_builder(&mut self.fonts, words, 1.0, false);
            b.push_default(StyleProperty::FontFamily(FontFamily::List(Cow::Owned(stack))));
            b.push_default(StyleProperty::FontSize(high));
            b.push_default(StyleProperty::FontWeight(look.weight.map_or(own, FontWeight::new)));
            b.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(look.line.unwrap_or(LINE))));
            // Made smaller, everything is.
            b.push_default(StyleProperty::LetterSpacing(look.spacing.unwrap_or(0.0) * high / look.size.unwrap_or(high)));
            b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
            let mut layout = b.build(words);
            let align = look.align.unwrap_or_default();
            // This has to be before the lines are broken.
            layout.set_alignment(match align { Align::Left => Alignment::Left, Align::Center => Alignment::Center, Align::Right => Alignment::Right }, AlignmentOptions { align_when_overflowing: true, ..Default::default() });
            layout.break_all_lines((fit == Fit::Wrap).then_some(size[0].max(0.0)));

            // Lines that were not broken are lined up with the widest of them, which goes to its side of the box.
            let over = if fit == Fit::Wrap { 0.0 } else { size[0] - layout.width() };
            let left = match align { Align::Left => 0.0, Align::Center => over / 2.0, Align::Right => over };
            let top = match look.valign.unwrap_or_default() { Valign::Top => 0.0, Valign::Middle => (size[1] - layout.height()) / 2.0, Valign::Bottom => size[1] - layout.height() };

            let (mut path, mut parts, mut lines, mut missing) = (Path::builder(), vec![], vec![], vec![]);
            for line in layout.lines() {
                let m = line.metrics();
                let hangs = if layout.is_rtl() { m.hanging_advance } else { 0.0 };
                lines.push(Line { range: line.text_range(), bounds: [left + m.inline_min_coord + m.offset + hangs, top + m.block_min_coord, m.advance - m.hanging_advance, m.line_height], base: top + m.baseline });
                for run in line.runs() {
                    let Ok(font) = FontRef::from_index(run.font().data.as_ref(), run.font().index) else { continue };
                    let known = font.charmap();
                    for c in run.clusters().filter(|c| c.glyphs().any(|g| g.id == 0)) {
                        for c in words.get(c.text_range()).unwrap_or_default().chars() { if !c.is_control() && known.map(c).is_none() && !missing.contains(&c) { missing.push(c); } }
                    }
                }
                for item in line.items() {
                    let PositionedLayoutItem::GlyphRun(glyphs) = item else { continue };
                    let run = glyphs.run();
                    let Ok(font) = FontRef::from_index(run.font().data.as_ref(), run.font().index) else { continue };
                    // Without these every weight is drawn as regular.
                    let coords: Vec<NormalizedCoord> = run.normalized_coords().iter().map(|c| NormalizedCoord::from_bits(c.to_bits())).collect();
                    let outlines = font.outline_glyphs();
                    for g in glyphs.positioned_glyphs() {
                        let (x, y) = (left + g.x, top + g.y);
                        if g.id == 0 { empty(&mut path, x + (g.advance - high * 0.5) / 2.0, y, high); parts.push(2); continue }
                        let Some(outline) = outlines.get(GlyphId::new(g.id)) else { continue };
                        let mut pen = Pen { to: &mut path, at: [x, y], open: false, parts: 0 };
                        // A broken glyph is left out, as far as it was not drawn yet.
                        let _ = outline.draw(DrawSettings::unhinted(Size::new(run.font_size()), LocationRef::new(&coords)), &mut pen);
                        pen.close();
                        parts.push(pen.parts);
                    }
                }
            }
            Laid { path: path.build(), bounds: around(&lines), size: high, lines, missing, parts, around: OnceLock::new() }
        }
    }

    /// Stands for a character that no font has. It is as high as a capital letter.
    fn empty(path: &mut Builder, x: f32, base: f32, size: f32) {
        let (w, h, line) = (size * 0.5, size * 0.7, size * 0.05);
        path.add_rectangle(&Box2D::new(point(x, base - h), point(x + w, base)), Winding::Positive);
        path.add_rectangle(&Box2D::new(point(x + line, base - h + line), point(x + w - line, base - line)), Winding::Negative);
    }

    fn around(lines: &[Line]) -> [f32; 4] {
        let Some(first) = lines.first() else { return [0.0; 4] };
        let [x, y, w, h] = first.bounds;
        let [l, t, r, b] = lines.iter().fold([x, y, x + w, y + h], |a, l| { let [x, y, w, h] = l.bounds; [a[0].min(x), a[1].min(y), a[2].max(x + w), a[3].max(y + h)] });
        [l, t, r - l, b - t]
    }
}

#[cfg(all(test, feature = "text"))]
mod tests {
    use super::*;
    use crate::format::{Ease, Key as Drawing, Kind, Scene};
    use crate::tween::between;
    use crate::{Library, Painter, hit, play};

    const INTER: &str = "fonts/Inter.ttf";
    fn bytes() -> Arc<[u8]> { std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../strobe-core/template/fonts/Inter.ttf")).unwrap().into() }
    fn fonts() -> Fonts { let mut f = Fonts::default(); assert!(f.add(INTER, bytes())); f }
    fn inter(size: f32) -> Letters { Letters { font: Some(INTER.into()), size: Some(size), ..Default::default() } }
    fn words(text: &str, w: f32, h: f32) -> Shape { Shape { text: Some(text.into()), fill: Some("#000000".into()), ..Shape::new("t", Kind::Text, 10.0, 20.0, w, h) } }
    fn styles(list: Value) -> Result<Styles, Bad> { Styles::parse(&json!({ "strobe": 1, "styles": list })) }
    fn library() -> Library {
        let styles = styles(json!([{ "name": "Text", "font": INTER, "size": 24 }, { "name": "Title", "size": 46, "weight": 800, "align": "center" }])).unwrap();
        Library { styles, fonts: Arc::new(fonts().into()), ..Default::default() }
    }
    fn scene(shapes: Vec<Shape>) -> Scene { let mut s = Scene::new("Test"); s.layers[0].keys[0].shapes = shapes; s }

    #[test]
    fn texts_survive_a_round_trip() {
        let lines = [
            r##"{"id":"shape-4","kind":"text","x":440.0,"y":80.0,"w":400.0,"h":60.0,"text":"Press Play\nto begin","style":"Title","fill":"#ef4444"}"##,
            r##"{"id":"small","kind":"text","x":440.0,"y":150.0,"w":400.0,"h":30.0,"text":"v1","style":"Text","letters":{"size":14.0,"align":"right"},"fit":"shrink","fill":"#1f2430"}"##,
            r##"{"id":"none","kind":"text","x":0.0,"y":0.0,"w":0.0,"h":0.0,"text":""}"##,
        ];
        let s = scene(lines.iter().map(|l| serde_json::from_str(l).unwrap()).collect());
        let text = s.to_text();
        for l in lines { assert!(text.contains(l), "{text}"); }
        assert_eq!(Scene::parse(&text).unwrap(), s);
        assert_eq!(s.texts().count(), 3);
        // Other shapes say nothing of it.
        let old = scene(vec![Shape::new("r", Kind::Rect, 0.0, 0.0, 1.0, 1.0)]).to_text();
        for word in ["\"text\"", "style", "letters", "fit"] { assert!(!old.contains(word), "{old}"); }
    }

    #[test]
    fn mistakes_with_texts_are_explained() {
        let wrong = |kind: &str, more: &str| { let l = format!(r##"{{"id":"t","kind":"{kind}","x":0,"y":0,"w":9,"h":9{more}}}"##); serde_json::from_str::<Shape>(&l).map_err(|e| e.to_string()).and_then(|s| scene(vec![s]).check()).unwrap_err() };
        for more in [r#","text":"a""#, r#","style":"Text""#, r#","letters":{}"#, r#","fit":"line""#] { let e = wrong("rect", more); assert!(e.contains("only a shape of the kind text"), "{e}"); }
        for (more, says) in [
            ("", "needs its words"), (r#","text":"a","points":[[0,0],[1,1]]"#, "no points or src"), (r#","text":"a","src":"a.svg""#, "no points or src"),
            (r#","text":"a","letters":{"size":0}"#, "above 0"), (r#","text":"a","letters":{"align":"justify"}"#, "`justify`"), (r#","text":"a","letters":{"colour":1}"#, "`colour`"),
            (r#","text":"a","letters":{"font":"../a.ttf"}"#, "not a file in the project"), (r#","text":"a","letters":{"weight":0}"#, "1 to 1000"), (r#","text":"a","fit":"grow""#, "`grow`"),
        ] { let e = wrong("text", more); assert!(e.contains(says), "{more}: {e}"); }
    }

    #[test]
    fn styles_survive_a_round_trip() {
        let s = styles(json!([{ "name": "Text", "font": INTER, "size": 24 }, { "name": "Title: \"big\"", "font": INTER, "size": 46, "weight": 800, "align": "center", "line": 1.4, "spacing": 0.2, "valign": "middle", "also": ["fonts/b.otf"], "sets": ["basic", "greek"], "chars": "♥★" }, { "name": "Bare" }])).unwrap();
        let text = s.to_text();
        assert_eq!(Styles::parse(&serde_json::from_str(&text).unwrap()).unwrap(), s, "{text}");
        assert_eq!(text.lines().filter(|l| l.contains("\"name\"")).count(), 3, "{text}");
        assert_eq!(Styles::parse(&serde_json::from_str(&Styles::default().to_text()).unwrap()).unwrap(), Styles::default());
        assert!(s.check().is_empty());
        let twice = styles(json!([{ "name": "A" }, { "name": "B" }, { "name": "A" }])).unwrap().check();
        assert!(twice.len() == 1 && twice[0].at == ["styles", "2"] && twice[0].says.contains("called A"), "{twice:?}");
    }

    #[test]
    fn mistakes_in_styles_are_explained() {
        for (style, field, says) in [
            (json!({ "name": "A", "size": 0 }), "size", "above 0"), (json!({ "name": "A", "size": "big" }), "size", "big"), (json!({ "name": "A", "align": "justify" }), "align", "justify"),
            (json!({ "name": "A", "font": "/usr/a.ttf" }), "font", "not a file in the project"), (json!({ "name": "A", "also": ["../a.ttf"] }), "also", "not a file in the project"),
            (json!({ "name": "A", "colour": "red" }), "colour", "colour"), (json!({ "name": "A", "sets": ["klingon"] }), "sets", "klingon"), (json!({ "name": "A", "chars": 7 }), "chars", "takes text"),
        ] { let e = styles(json!([style])).unwrap_err(); assert!(e.at == ["styles", "0", field] && e.says.contains(says), "{e:?}"); }
        for (file, says) in [(json!([]), "strobe: 1"), (json!({ "styles": [] }), "missing"), (json!({ "strobe": 2, "styles": [] }), "format 2"), (json!({ "strobe": 1 }), "list"), (json!({ "strobe": 1, "styles": [{}] }), "needs a name"), (json!({ "strobe": 1, "styles": [], "more": 1 }), "\"more\"")] {
            let e = Styles::parse(&file).unwrap_err();
            assert!(e.says.contains(says), "{e:?}");
        }
    }

    #[test]
    fn a_shape_goes_over_its_style() {
        let styles = library().styles;
        let look = |style: Option<&str>, letters: Option<Letters>| look(&styles, &Shape { style: style.map(Into::into), letters: letters.map(Box::new), ..words("a", 9.0, 9.0) });
        let plain = look(None, None);
        assert_eq!((plain.font.as_deref(), plain.size, plain.line, plain.align, plain.valign), (Some(INTER), Some(24.0), Some(1.2), Some(Align::Left), Some(Valign::Top)));
        assert_eq!(look(Some("Headline"), None), plain);
        let title = look(Some("Title"), Some(Letters { size: Some(30.0), ..Default::default() }));
        assert_eq!((title.font.as_deref(), title.size, title.weight, title.align), (Some(INTER), Some(30.0), Some(800.0), Some(Align::Center)));
    }

    #[test]
    fn words_wrap_or_stay_on_one_line_or_shrink() {
        let mut f = fonts();
        let mut lines = |text: &str, fit, w| f.lay(text, &inter(24.0), fit, [w, 200.0]).lines.len();
        assert_eq!((lines("one two three", Fit::Wrap, 60.0), lines("one two three", Fit::Wrap, 400.0), lines("one two three", Fit::Line, 60.0), lines("one two three", Fit::Shrink, 60.0)), (3, 1, 1, 1));
        assert_eq!((lines("one\ntwo", Fit::Line, 60.0), lines("one\n", Fit::Wrap, 60.0), lines("", Fit::Wrap, 60.0)), (2, 2, 0));
        // One long word breaks, and does not leave the box. Without any width there is an end to it too.
        assert!(lines("Donaudampfschiff", Fit::Wrap, 60.0) > 2 && lines("abc", Fit::Wrap, 0.0) >= 3);
        for l in &f.lay("Donaudampfschiff", &inter(24.0), Fit::Wrap, [60.0, 200.0]).lines { assert!(l.bounds[2] <= 60.01, "{l:?}"); }

        let whole = f.lay("one two three", &inter(24.0), Fit::Line, [0.0, 0.0]).bounds[2];
        let half = f.lay("one two three", &inter(24.0), Fit::Shrink, [whole / 2.0, 200.0]);
        assert!((half.size - 12.0).abs() < 0.12 && half.bounds[2] <= whole / 2.0 * 1.01, "{} {:?}", half.size, half.bounds);
        assert_eq!(f.lay("one two three", &inter(24.0), Fit::Shrink, [whole * 3.0, 200.0]).size, 24.0);
        assert!((f.lay("one two three", &inter(24.0), Fit::Shrink, [whole * 3.0, 14.4]).size - 12.0).abs() < 0.12);
        // Room between letters gets smaller too.
        let wide = Letters { spacing: Some(10.0), ..inter(24.0) };
        let full = f.lay("one two", &wide, Fit::Line, [0.0; 2]).bounds[2];
        assert!((f.lay("one two", &wide, Fit::Shrink, [full / 2.0, 200.0]).bounds[2] - full / 2.0).abs() < 1.0);
    }

    #[test]
    fn the_box_places_the_words() {
        let mut f = fonts();
        for fit in [Fit::Wrap, Fit::Line, Fit::Shrink] {
            let mut at = |align, valign| f.lay("Hello you", &Letters { align: Some(align), valign: Some(valign), ..inter(24.0) }, fit, [300.0, 100.0]).bounds;
            let [x, y, w, h] = at(Align::Center, Valign::Middle);
            assert!((x + w / 2.0 - 150.0).abs() < 0.5 && (y + h / 2.0 - 50.0).abs() < 0.5, "{fit:?}: {x} {y} {w} {h}");
            let [x, y, w, h] = at(Align::Right, Valign::Bottom);
            assert!((x + w - 300.0).abs() < 0.5 && (y + h - 100.0).abs() < 0.5, "{fit:?}: {x} {y} {w} {h}");
            let [x, y, ..] = at(Align::Left, Valign::Top);
            assert!(x.abs() < 0.5 && y.abs() < 0.5, "{fit:?}: {x} {y}");
        }
        // Wider and taller than its box, it sticks out on both sides.
        let [x, y, w, h] = f.lay("Hello you", &Letters { align: Some(Align::Center), valign: Some(Valign::Middle), ..inter(24.0) }, Fit::Line, [20.0, 10.0]).bounds;
        assert!(x < 0.0 && y < 0.0 && (x + w / 2.0 - 10.0).abs() < 0.5 && (y + h / 2.0 - 5.0).abs() < 0.5);
        // The shorter line stands in the middle of the longer one.
        let two = f.lay("Hello you\nHi", &Letters { align: Some(Align::Center), ..inter(24.0) }, Fit::Line, [300.0, 100.0]);
        for l in &two.lines { assert!((l.bounds[0] + l.bounds[2] / 2.0 - 150.0).abs() < 0.5, "{l:?}"); }
        assert_eq!(two.lines[1].range, 10..12);
    }

    #[test]
    fn what_no_font_has_is_told_and_shown_as_a_box() {
        let mut f = fonts();
        let laid = f.lay("a漢b漢\n\t", &inter(24.0), Fit::Line, [0.0; 2]);
        assert_eq!(laid.missing, ['漢']);
        let empty = f.lay("漢", &inter(100.0), Fit::Line, [0.0; 2]);
        let b = lyon::algorithms::aabb::bounding_box(empty.path.iter());
        assert!((b.width() - 50.0).abs() < 0.1 && (b.height() - 70.0).abs() < 0.1, "{b:?}");
        // A tiny font that has nothing but a square for this character is made of Inter by hand.
        assert!(f.add("fonts/Second.ttf", with('漢').into()));
        let both = Letters { also: vec!["fonts/Second.ttf".into()], ..inter(24.0) };
        let laid = f.lay("a漢字", &both, Fit::Line, [0.0; 2]);
        assert_eq!(laid.missing, ['字']);
        assert!(f.lay("漢", &both, Fit::Line, [0.0; 2]).path.iter().count() > 0);
    }

    /// Inter with its letter A under another character: its table of characters is written anew, with one entry.
    fn with(c: char) -> Vec<u8> {
        let mut font = bytes().to_vec();
        let int = |f: &[u8], at: usize| u32::from_be_bytes(f[at..at + 4].try_into().unwrap()) as usize;
        let glyph = { use skrifa::MetadataProvider; skrifa::FontRef::new(&font).unwrap().charmap().map('A').unwrap().to_u32() };
        let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
        let entry = (0..tables).map(|i| 12 + i * 16).find(|at| &font[*at..at + 4] == b"cmap").unwrap();
        let mut table: Vec<u8> = [0u16, 1, 3, 10, 0, 12, 12, 0].iter().flat_map(|n| n.to_be_bytes()).collect();
        table.extend([28u32, 0, 1, c as u32, c as u32, glyph].iter().flat_map(|n| n.to_be_bytes()));
        let at = int(&font, entry + 8);
        assert!(int(&font, entry + 12) >= table.len());
        font[at..at + table.len()].copy_from_slice(&table);
        font[entry + 12..entry + 16].copy_from_slice(&(table.len() as u32).to_be_bytes());
        font
    }

    #[test]
    fn weights_and_files_make_a_difference_and_the_rest_is_kept() {
        let mut f = fonts();
        let weight = |w| Letters { weight: Some(w), ..inter(24.0) };
        let (thin, bold) = (f.lay("Weight", &weight(400.0), Fit::Line, [0.0; 2]), f.lay("Weight", &weight(800.0), Fit::Line, [0.0; 2]));
        assert!(bold.bounds[2] > thin.bounds[2] + 1.0);
        // The outlines are the bold ones, not only their places.
        let first = |l: &Laid| l.path.iter().skip(1).step_by(3).take(20).map(|e| e.to().x).collect::<Vec<_>>();
        assert_ne!(first(&thin), first(&bold));
        assert_eq!(f.lay("Weight", &inter(24.0), Fit::Line, [0.0; 2]).bounds, thin.bounds);
        assert!(Arc::ptr_eq(&bold, &f.lay("Weight", &weight(800.0), Fit::Line, [0.0; 2])));
        for i in 0..KEEP + 10 { f.lay(&i.to_string(), &inter(9.0), Fit::Line, [0.0; 2]); }
        assert!(f.kept.len() <= KEEP && f.kept.len() >= KEEP / 2);
        let last = f.lay("2009", &inter(9.0), Fit::Line, [0.0; 2]);
        assert!(!f.add("fonts/no.ttf", Arc::from(&b"no font"[..])) && !f.has("fonts/no.ttf"));
        assert!(Arc::ptr_eq(&last, &f.lay("2009", &inter(9.0), Fit::Line, [0.0; 2])));
        // Another file under the same name counts at once, and a font that is gone draws nothing.
        assert!(f.add(INTER, with('漢').into()));
        assert_eq!(f.lay("2009", &inter(9.0), Fit::Line, [0.0; 2]).missing, ['2', '0', '9']);
        f.retain(|_| false);
        assert_eq!(f.lay("2009", &inter(9.0), Fit::Line, [0.0; 2]).lines.len(), 0);
    }

    #[test]
    fn a_text_moves_and_grows_in_a_tween() {
        let l = library();
        let sized = |size: Option<f32>| size.map(|n| Box::new(Letters { size: Some(n), ..Default::default() }));
        let a = Shape { letters: sized(Some(20.0)), ..words("Hello", 100.0, 40.0) };
        let b = Shape { x: 110.0, rot: 90.0, fill: Some("#ffffff".into()), letters: sized(Some(40.0)), text: Some("Bye".into()), style: Some("Title".into()), ..a.clone() };
        let s = between(&a, &b, 0.5);
        assert_eq!((s.x, s.rot, s.fill.as_deref(), s.text.as_deref(), s.style.as_deref()), (60.0, 45.0, Some("#808080"), Some("Hello"), None));
        assert_eq!(l.lay(&s).unwrap().size, 30.0);
        // Only one of them has a size of its own: the other has its style's, 24.
        let plain = Shape { letters: None, ..b.clone() };
        assert_eq!([0.25, 0.5].map(|t| l.lay(&between(&a, &plain, t)).unwrap().size), [21.0, 22.0]);
        assert_eq!([0.25, 0.5].map(|t| l.lay(&between(&Shape { letters: None, ..a.clone() }, &b, t)).unwrap().size), [28.0, 32.0]);
        assert_eq!(between(&Shape { letters: None, ..a.clone() }, &plain, 0.5).letters, None);
        // It turns into nothing else: with the same id it waits, with another both fade.
        let ball = Shape { fill: Some("#000000".into()), ..Shape::new("t", Kind::Ellipse, 0.0, 0.0, 9.0, 9.0) };
        assert_eq!(between(&a, &ball, 0.9), a);
        let mut layer = scene(vec![a]).layers.remove(0);
        layer.keys[0].tween = Some(Ease::Linear);
        layer.keys.push(Drawing { at: 11, tween: None, shapes: vec![Shape { id: "o".into(), ..ball }] });
        assert_eq!(crate::tween::shapes_at(&layer, 6).iter().map(|s| (s.kind, s.opacity)).collect::<Vec<_>>(), [(Kind::Text, 0.5), (Kind::Ellipse, 0.5)]);
    }

    #[test]
    fn letters_are_drawn_in_their_place() {
        let l = library();
        let drawn = |s: &Shape, l: &Library, scale: f32| {
            let mut p = Painter::new();
            p.begin([0.0; 2], scale);
            p.shape(s, l);
            let v = p.mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>();
            v.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, p| [a[0].min(p[0]), a[1].min(p[1]), a[2].max(p[0]), a[3].max(p[1])])
        };
        let near = |a: [f32; 4], b: [f32; 4]| assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0), "{a:?} is not {b:?}");
        let s = words("Hello", 100.0, 40.0);
        let [x0, y0, x1, y1] = drawn(&s, &l, 1.0);
        assert!(x0 > 10.0 && x1 < 110.0 && y0 > 20.0 && y1 < 50.0 && x1 - x0 > 40.0, "{x0} {y0} {x1} {y1}");
        near(drawn(&s, &l, 2.0), [x0 * 2.0, y0 * 2.0, x1 * 2.0, y1 * 2.0]);
        near(drawn(&Shape { flip: true, ..s.clone() }, &l, 1.0), [120.0 - x1, y0, 120.0 - x0, y1]);
        near(drawn(&Shape { rot: 180.0, ..s.clone() }, &l, 1.0), [120.0 - x1, 80.0 - y1, 120.0 - x0, 80.0 - y0]);
        // An outline goes around the letters, slanted or not.
        let outlined = Shape { fill: None, stroke: Some("#ff0000".into()), width: 6.0, ..s.clone() };
        near(drawn(&outlined, &l, 1.0), [x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0]);
        let slanted = drawn(&Shape { skew: 30.0, ..outlined }, &l, 1.0);
        assert!(slanted[0] < x0 && (slanted[3] - y1 - 3.0).abs() < 1.0, "{slanted:?}");
        // The box of a line that does not wrap may have no width at all.
        assert!(drawn(&Shape { w: 0.0, h: 0.0, fit: Fit::Line, ..s.clone() }, &l, 1.0)[2] > 50.0);
        // Its own font is not there: the usual one. No font at all: nothing, and no crash.
        let lost = Shape { letters: Some(Box::new(Letters { font: Some("fonts/gone.ttf".into()), ..Default::default() })), ..s.clone() };
        near(drawn(&lost, &l, 1.0), [x0, y0, x1, y1]);
        assert_eq!(drawn(&s, &Library::default(), 1.0)[0], f32::MAX);
        assert!(hit::hits(&s, play::Place::LOOSE, [15.0, 55.0], 0.0, &l, &crate::Values::new()) && !hit::hits(&s, play::Place::LOOSE, [5.0, 55.0], 0.0, &l, &crate::Values::new()));
    }

    fn setting(name: &str, kind: &str, value: Value) -> crate::Setting { serde_json::from_value(json!({ "name": name, "type": kind, "value": value })).unwrap() }
    fn label() -> crate::Setting { setting("label", "text", json!("Button")) }
    /// The corners of what is drawn.
    fn seen(draw: impl FnOnce(&mut Painter)) -> Vec<[f32; 2]> {
        let mut p = Painter::new();
        p.begin([0.0; 2], 1.0);
        draw(&mut p);
        p.mesh.vertices.iter().map(|v| v.pos).collect()
    }

    #[test]
    fn a_scene_shows_its_own_values_or_those_it_is_given() {
        let l = library();
        let mut s = scene(vec![words("Score {score:,}", 300.0, 40.0), Shape { id: "debug".into(), tie: [("show".into(), "debug".into())].into(), y: 90.0, ..words("Debug", 300.0, 40.0) }]);
        s.settings = vec![setting("score", "number", json!(12500)), setting("debug", "yesno", json!(false))];
        let plain = |text: &str| seen(|p| p.shape(&words(text, 300.0, 40.0), &l));
        let with = |set: Value| seen(|p| p.scene_with(&s, 1, &l, &serde_json::from_value(set).unwrap()));
        let own = seen(|p| p.scene(&s, 1, &l));
        assert_eq!(own, plain("Score 12,500"));
        assert_eq!(seen(|p| p.edited(&s, crate::Now { frame: 1, passed: 0, fps: 24.0 }, &l)), own);
        assert_eq!(with(json!({ "score": 7 })), plain("Score 7"));
        assert_ne!(own, plain("Score 7"));
        // What does not fit is as if it were not there. A tie follows the settings of the scene too.
        assert_eq!(with(json!({ "score": "many", "more": 1 })), own);
        assert!(with(json!({ "debug": true })).len() > own.len());
        // The same words are laid out once, also when the text is written in another way.
        let values = crate::settings::of(&s, &Default::default());
        assert!(Arc::ptr_eq(&l.lay_with(&words("Score {score:,}", 300.0, 40.0), &values).unwrap(), &l.lay(&words("Score 12,500", 300.0, 40.0)).unwrap()));
    }

    #[test]
    fn a_clip_shows_the_values_of_its_instance() {
        let mut l = library();
        let mut button = Scene { settings: vec![label()], length: 3, background: String::new(), ..scene(vec![words("{label}", 100.0, 40.0)]) };
        button.layers[0].keys = (1..=3).map(|at| Drawing { at, tween: None, shapes: vec![Shape { y: at as f32, ..words("{label}", 100.0, 40.0) }] }).collect();
        button.labels = serde_json::from_value(json!([{ "at": 1, "name": "up" }, { "at": 2, "name": "over" }, { "at": 3, "name": "down" }])).unwrap();
        let size = button.size;
        l.clips.insert("library/Button.clip.yaml".into(), Arc::new(button));
        let on = |more: Value| { let mut s = json!({ "id": "b", "kind": "clip", "x": 0, "y": 0, "w": size[0], "h": size[1], "src": "library/Button.clip.yaml" }); s.as_object_mut().unwrap().extend(more.as_object().unwrap().clone()); serde_json::from_value::<Shape>(s).unwrap() };
        for first in 1..=3 {
            let text = |t: &str| seen(|p| p.shape(&Shape { y: first as f32, ..words(t, 100.0, 40.0) }, &l));
            assert_eq!(seen(|p| p.shape(&on(json!({ "play": "hold", "first": first, "set": { "label": "Play" } })), &l)), text("Play"), "frame {first}");
            assert_eq!(seen(|p| p.shape(&on(json!({ "play": "hold", "first": first })), &l)), text("Button"), "frame {first}");
        }
        // It does not see what is around it, unless that is passed on.
        let around = |s: Shape| { let s = Scene { settings: vec![setting("label", "text", json!("Outside"))], ..scene(vec![s]) }; seen(|p| p.scene(&s, 1, &l)) };
        let text = |t: &str| seen(|p| p.shape(&Shape { y: 1.0, ..words(t, 100.0, 40.0) }, &l));
        assert_eq!(around(on(json!({}))), text("Button"));
        assert_eq!(around(on(json!({ "tie": { "set.label": "label" } }))), text("Outside"));
        // A named value is seen everywhere, and a setting goes before it.
        l.names = [("LEVEL".to_owned(), 3.0), ("label".to_owned(), 4.0)].into();
        assert_eq!(seen(|p| p.shape(&words("{LEVEL:00}", 90.0, 40.0), &l)), seen(|p| p.shape(&words("03", 90.0, 40.0), &l)));
        assert_eq!(seen(|p| p.shape(&on(json!({})), &l)), seen(|p| p.shape(&Shape { y: 1.0, ..words("Button", 100.0, 40.0) }, &l)));
    }

    #[test]
    fn a_line_goes_around_a_letter_and_not_through_it() {
        let mut f = fonts();
        let long = |p: &Path| lyon::algorithms::length::approximate_length(p.iter(), 0.01);
        // The t of Inter is a stem and a bar that lie over each other. An o is not put together, and keeps its curves.
        let t = f.lay("t", &inter(100.0), Fit::Line, [0.0; 2]);
        assert!(long(t.around()) < long(&t.path) - 10.0, "{} {}", long(t.around()), long(&t.path));
        let o = f.lay("o", &inter(100.0), Fit::Line, [0.0; 2]);
        assert!(o.around().iter().eq(o.path.iter()));
        // Every line of it lies between what is filled and what is not, so the letter is as large as before.
        let b = |p: &Path| lyon::algorithms::aabb::bounding_box(p.iter());
        let (was, is) = (b(&t.path), b(t.around()));
        assert!((was.min - is.min).length() < 0.1 && (was.max - is.max).length() < 0.1, "{was:?} {is:?}");
        // Every letter of the alphabet closes.
        for weight in [100.0, 400.0, 650.0, 800.0] { for size in [13.7, 100.0] {
            for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789&@$%ßæøÅçķ".chars() {
                let l = f.lay(&c.to_string(), &Letters { weight: Some(weight), ..inter(size) }, Fit::Line, [0.0; 2]);
                assert!(l.around().iter().all(|e| !matches!(e, lyon::path::Event::End { close: false, .. })), "{c}, weight {weight}, size {size}");
            }
        } }
    }

    #[test]
    fn many_texts_are_laid_out_quickly() {
        let mut f = fonts();
        let start = std::time::Instant::now();
        for i in 0..1000 { f.lay(&format!("Score {i}"), &inter(24.0), Fit::Wrap, [200.0, 40.0]); }
        let took = start.elapsed();
        println!("1,000 texts took {took:?}");
        if !cfg!(debug_assertions) { assert!(took.as_secs_f32() < 1.0, "{took:?}"); }
    }
}
