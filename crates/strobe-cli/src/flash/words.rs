//! Edit texts of a .swf as Strobe text shapes, and the glow and shadow filters that act as an outline.
use super::*;
use strobe_player::text::{Align, Valign};

/// An edit text, as it was in the .swf, with everything a text shape needs.
#[derive(Clone, Debug)]
pub struct Text {
    /// Its box in pixels, from its own zero point: left, top, right, bottom.
    pub bounds: [f64; 4],
    /// The size of the letters in pixels. None: the usual size.
    pub size: Option<f32>,
    /// The colour of the letters. None: the usual colour.
    pub color: Option<String>,
    /// Where the letters sit in the box.
    pub align: Option<Align>,
    pub valign: Option<Valign>,
    /// The name of the font, when the file names one. None: the usual font.
    pub font: Option<String>,
    /// The variable it was tied to, such as "_root.score".
    pub variable: Option<String>,
    /// The words it began with.
    pub initial: String,
    /// Whether it is a text a person could type into.
    pub input: bool,
}

/// Reads an edit text into what a text shape needs. `fonts` names the fonts by their number in the file.
pub fn read(e: &swf::EditText, fonts: &BTreeMap<u16, String>) -> Text {
    let b = e.bounds();
    let font = e.font_id().and_then(|id| fonts.get(&id)).filter(|n| !n.trim().is_empty()).cloned()
        .or_else(|| e.font_class().map(|c| words(c)).filter(|n| !n.trim().is_empty()));
    Text {
        bounds: [b.x_min.to_pixels(), b.y_min.to_pixels(), b.x_max.to_pixels(), b.y_max.to_pixels()],
        size: e.height().map(|h| h.to_pixels() as f32),
        color: e.color().map(css),
        align: e.layout().map(|l| align(l.align)),
        valign: None,
        font,
        variable: (!e.variable_name().is_empty()).then(|| words(e.variable_name())),
        initial: clean(e.initial_text().map(words).unwrap_or_default()),
        input: !e.was_static() && !e.is_read_only(),
    }
}

/// The style an edit text takes: the name of its own font, for a style in `fonts/styles.yaml`.
/// None when no font is named, and the text keeps the usual style. The maker puts the real font file
/// under that name later; until then the style is the Inter every new project begins with.
pub fn style(text: &Text) -> Option<String> {
    text.font.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

/// The words of a DefineText, read from the codes of the font's glyphs. Empty when the font is not there.
/// `codes` names each font's glyph codes by its number in the file, in the order of its glyphs.
pub fn define_text(t: &swf::Text, codes: &BTreeMap<u16, Vec<u16>>) -> String {
    let mut out = String::new();
    for r in &t.records {
        let Some(gs) = codes.get(&r.font_id.unwrap_or(0)) else { continue };
        for g in &r.glyphs { if let Some(&code) = gs.get(g.index as usize) && let Some(c) = char::from_u32(code as u32) { out.push(c) } }
    }
    out
}

fn align(a: swf::TextAlign) -> Align {
    match a { swf::TextAlign::Center => Align::Center, swf::TextAlign::Left => Align::Left, swf::TextAlign::Right | swf::TextAlign::Justify => Align::Right }
}

/// The words without Flash's HTML, with their lines kept.
fn clean(s: String) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in s.chars() { match c { '<' => tag = true, '>' => tag = false, '\r' => {}, c if !tag => out.push(c), _ => {} } }
    out.replace("\r\n", "\n")
}

/// A glow or shadow that acts as an outline: the colour to draw it in, and how wide the stroke is in pixels.
/// It is one when it is not `INNER` or `KNOCKOUT`, `strength` is 4 or more, and for a shadow `distance` is at most 1.
/// `scale` is the scale of the place the text stands in.
pub fn outline(filter: &swf::Filter, scale: f64) -> Option<(String, f32)> {
    outline_colour(filter, scale).map(|(color, width)| (css(color), width))
}

/// Like `outline`, but the colour as a `Color`, for drawing into an SVG.
pub fn outline_colour(filter: &swf::Filter, scale: f64) -> Option<(Color, f32)> {
    let (color, blur_x, blur_y, strength, distance) = match filter {
        swf::Filter::GlowFilter(g) => (g.color, g.blur_x.to_f64(), g.blur_y.to_f64(), g.strength.to_f32() as f64, None),
        swf::Filter::DropShadowFilter(s) => (s.color, s.blur_x.to_f64(), s.blur_y.to_f64(), s.strength.to_f32() as f64, Some(s.distance.to_f64())),
        _ => return None,
    };
    let inner = match filter { swf::Filter::GlowFilter(g) => g.is_inner(), swf::Filter::DropShadowFilter(s) => s.is_inner(), _ => false };
    let knockout = match filter { swf::Filter::GlowFilter(g) => g.is_knockout(), swf::Filter::DropShadowFilter(s) => s.is_knockout(), _ => false };
    if inner || knockout || strength < 4.0 || distance.is_some_and(|d| d > 1.0) { return None }
    // The glow reaches about half of the blur out from the letter, and a stroke half inside, so the stroke is the blur.
    Some((color, (blur_x.max(blur_y) * scale) as f32))
}

/// A filter that is not an outline, in words for the notes: what it was and how strong it was.
pub fn says(filter: &swf::Filter) -> String {
    match filter {
        swf::Filter::GlowFilter(g) => format!("a glow in {}, blur {}, strength {}", css(g.color), n(g.blur_x.to_f64()), n(g.strength.to_f32() as f64)),
        swf::Filter::DropShadowFilter(s) => format!("a shadow in {}, blur {}, distance {}, strength {}", css(s.color), n(s.blur_x.to_f64()), n(s.distance.to_f64()), n(s.strength.to_f32() as f64)),
        swf::Filter::BlurFilter(b) => format!("a blur of {}", n(b.blur_x.to_f64())),
        swf::Filter::BevelFilter(_) => "a bevel".into(),
        swf::Filter::GradientGlowFilter(_) => "a gradient glow".into(),
        swf::Filter::GradientBevelFilter(_) => "a gradient bevel".into(),
        swf::Filter::ConvolutionFilter(_) => "a convolution".into(),
        swf::Filter::ColorMatrixFilter(_) => "a colour matrix".into(),
    }
}

fn n(v: f64) -> String { let r = (v * 100.0).round() / 100.0; if r == r.round() { format!("{}", r as i64) } else { format!("{r}") } }
