//! strobe map picture: a map by itself, with its places and what can be shown over it.
use crate::tools::{Answer, Wrong, listed};
use serde_json::{Value, json};
use std::path::PathBuf;
use strobe_core::look::{Ask, Look};
use strobe_core::{Project, project::slug};
use strobe_game::hint;

/// Behind the map. A map has no background of its own.
const BACK: &str = "#2a2d35";

/// "10,4,20,12": the first and the last column and row.
fn area(text: &str, [w, h]: [u32; 2]) -> Result<[i32; 4], Wrong> {
    let bad = || Wrong::written(format!("area is \"{text}\"."), "Write the first column and row, then the last ones, such as 2,1,6,4.");
    let all = text.split(',').map(|n| n.trim().parse::<i32>()).collect::<Result<Vec<_>, _>>().map_err(|_| bad())?;
    let [c0, r0, c1, r1] = all[..] else { return Err(bad()) };
    let on = |c, r| (0..w as i32).contains(&c) && (0..h as i32).contains(&r);
    if on(c0, r0) && on(c1, r1) { Ok([c0, r0, c1, r1]) } else { Err(Wrong::written(format!("area {text} goes over the edge of the map."), format!("Its last column is {} and its last row {}.", w - 1, h - 1))) }
}

pub fn picture(p: &Project, input: &Value) -> Result<Answer, Wrong> {
    let path = input["path"].as_str().unwrap_or_default();
    if !strobe_player::names::is_map(path) { return Err(Wrong::written(format!("{path} is not a map."), "A map's name ends in .map.yaml. \"strobe files --kind map\" lists them.")) }
    let mut look = Look::open(p, path);
    if let Some(w) = look.wrong() { return Err(Wrong::new("failed", format!("{path}, line {}: {}", w.line, w.says), None)) }
    let size = look.map().size;
    let area = input["area"].as_str().map(|t| area(t, size)).transpose()?;
    for name in input["hide"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let layers = &look.map().layers;
        let Some(l) = layers.iter().find(|l| l.id == name).or_else(|| layers.iter().find(|l| l.called() == name)) else {
            let ids: Vec<&str> = layers.iter().map(|l| l.id.as_str()).collect();
            return Err(Wrong::written(format!("This map has no layer \"{name}\".{}", hint(name, ids.iter().copied())), format!("It has {}.", listed(&ids))))
        };
        let id = l.id.clone();
        look.run(Ask::Layer { id, on: false });
    }
    if input["no-objects"] == true { look.run(Ask::Objects { on: false }); }
    match input["show"].as_str() {
        None => {}
        Some(c) if look.columns().contains(&c) => look.run(Ask::Show { column: Some(c.into()) }),
        Some("heights") => look.run(Ask::Heights { on: true }),
        Some(c) => {
            let mut all = look.columns();
            all.push("heights");
            return Err(Wrong::written(format!("The tile set has no column \"{c}\".{}", hint(c, all.iter().copied())), format!("There is {}.", listed(&all))))
        }
    }
    let out = input["out"].as_str().map_or_else(|| std::env::temp_dir().join(format!("strobe-{}-map-{}.png", slug(&look.map().name).unwrap_or("map".into()), std::process::id())), PathBuf::from);
    if !out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { return Err(Wrong::written(format!("{} is not the name of a picture.", out.display()), "It has to end in .png.")) }
    let frame = look.frame(area, input["size"].as_u64().unwrap_or(1200) as f32);
    strobe_export::still(frame.size, BACK, &out, |p, _, _| look.picture(p, &frame))?;
    let iso = look.map().view.kind == strobe_player::strobe_map::Look::Iso;
    let edges = if iso { "Columns are along the lower left edge, rows along the lower right one." } else { "Columns are along the lower edge, rows along the left one." };
    let mut text = format!("{}, {} by {} cells: {}\n{edges}", look.map().name, size[0], size[1], out.display());
    let words = look.state()["words"].clone();
    let words: Vec<String> = words.as_array().into_iter().flatten().filter_map(|w| Some(format!("{} {}", w["color"].as_str()?, w["word"].as_str()?))).collect();
    if !words.is_empty() { text += &format!("\nColors: {}.", words.join(", ")); }
    let problems: Vec<&String> = look.notes().collect();
    for n in &problems { text += &format!("\nLeft out: {n}"); }
    Ok(Answer { text, data: Some(json!({ "out": out, "size": size, "area": area, "words": words, "problems": problems })), pictures: vec![out], ..Answer::default() })
}
