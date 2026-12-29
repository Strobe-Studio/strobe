//! A project's files for a running game. It only reads them. What the game saves is kept as long as it runs, or in the
//! project's folder for that.
use crate::{Project, Saves, scene_text};
use crate::project::{Shelf, gather};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard};
use strobe_game::Files;
use strobe_player::{Library, Scene, names};
use strobe_sound::{Tuning, take};

/// What was read, with the stamps of the files. Only what went well is kept, so what is wrong is said each time.
#[derive(Default)]
struct Kept { scenes: HashMap<String, (String, Arc<Scene>)>, libraries: HashMap<String, (Shelf, Library)>, problems: Vec<String> }

/// Gives a game the files of a project as they are when it first asks for them. They stay so until the game starts again.
pub struct Live { project: Project, kept: Arc<Mutex<Kept>>, libraries: HashMap<String, Library>,
    /// The files of clips that were asked for by name, or that there is none.
    clips: HashMap<String, Option<String>>,
    /// The sounds that were asked for: what is set beside them, and how many seconds they are long.
    sounds: HashMap<String, Result<(Tuning, f64), String>>,
    /// What the game saved. None in `folder`: it is forgotten with the game, so that each run is the same.
    saved: BTreeMap<String, String>, folder: Option<Saves> }

impl Live {
    pub fn new(project: Project) -> Self { Live { project, kept: Default::default(), libraries: HashMap::new(), clips: HashMap::new(), sounds: HashMap::new(), saved: BTreeMap::new(), folder: None } }

    /// What the game saves is still there the next time, as in the Play tab.
    pub fn keeping(self) -> Self { Live { folder: Some(Saves::of(&self.project)), ..self } }

    /// For the next start: what others changed meanwhile is read again, and the rest is there already.
    pub fn again(&self) -> Self {
        self.kept().problems.clear();
        Live { project: self.project.clone(), kept: self.kept.clone(), libraries: HashMap::new(), clips: HashMap::new(), sounds: HashMap::new(), saved: BTreeMap::new(), folder: self.folder.clone() }
    }

    /// What could not be drawn since the last start, each with its path.
    pub fn problems(&self) -> Vec<String> { self.kept().problems.clone() }

    fn kept(&self) -> MutexGuard<'_, Kept> { self.kept.lock().unwrap_or_else(|e| e.into_inner()) }

    fn read(&self, path: &str) -> Result<Arc<Scene>, String> {
        let stamp = self.project.stamp(path)?;
        if let Some((was, scene)) = self.kept().scenes.get(path) && *was == stamp { return Ok(scene.clone()) }
        // These errors name the file already.
        let (text, stamp) = self.project.read(path)?;
        let scene = Arc::new(scene_text::read(path, &text).map_err(|e| format!("{path}: {e}"))?);
        self.kept().scenes.insert(path.into(), (stamp, scene.clone()));
        Ok(scene)
    }

    fn measure(&self, path: &str) -> Result<(Tuning, f64), String> {
        let tuning = self.project.tuning(path)?;
        let long = take::seconds(&self.project.info(path)?.0).map_err(|e| format!("{path}: {e}"))?;
        tuning.fits(long).map_err(|e| format!("{path}: {e}"))?;
        Ok((tuning, long))
    }

    fn collect(&self, path: &str) -> Library {
        // Why it cannot be read was said when the scene was asked for.
        let Ok(scene) = self.read(path) else { return Library::default() };
        let (mut shelf, mut library) = self.kept().libraries.remove(path).unwrap_or_default();
        let news = gather(&self.project, &scene, &mut shelf, &mut library);
        let mut kept = self.kept();
        if news.problems.is_empty() { kept.libraries.insert(path.into(), (shelf, library.clone())); }
        kept.problems.extend(news.problems);
        library
    }
}

impl Files for Live {
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String> { self.read(path) }

    fn find(&mut self, stem: &str, what: &str) -> Option<String> {
        if let Some(known) = self.clips.get(stem).filter(|_| what == "clip") { return known.clone() }
        let found = names::both(stem, what).into_iter().find(|p| self.project.stamp(p).is_ok_and(|s| !s.is_empty()));
        // Code may ask for the same clip many times in every step.
        if what == "clip" { self.clips.insert(stem.into(), found.clone()); }
        found
    }

    fn library(&mut self, path: &str) -> &Library {
        if !self.libraries.contains_key(path) { let l = self.collect(path); self.libraries.insert(path.into(), l); }
        &self.libraries[path]
    }

    fn text(&mut self, path: &str) -> Result<String, String> { Ok(self.project.read(path)?.0) }

    fn tables(&mut self) -> Option<Vec<String>> {
        Some(self.project.files().into_iter().map(|f| f.path).filter(|p| ["data/", "levels/"].iter().any(|f| p.starts_with(f)) && [".csv", ".json"].iter().any(|e| p.ends_with(e))).collect())
    }

    fn sounds(&mut self) -> Vec<String> {
        self.project.list(usize::MAX).into_iter().map(|f| f.path).filter(|p| p.starts_with("audio/") || p.starts_with("music/")).collect()
    }

    fn sound(&mut self, path: &str, seed: u32) -> Result<f64, String> {
        if !self.sounds.contains_key(path) { let s = self.measure(path); self.sounds.insert(path.into(), s); }
        self.sounds[path].clone().map(|(tuning, long)| tuning.heard(seed.into(), long))
    }

    fn clips(&mut self) -> Option<Vec<String>> {
        Some(self.project.files().into_iter().map(|f| f.path).filter(|p| p.starts_with("library/") && names::is_clip(p)).collect())
    }

    fn keep(&mut self, name: &str, text: Option<&str>) -> Result<(), String> {
        match (&self.folder, text) {
            (Some(f), Some(t)) => f.keep(name, t),
            (Some(f), None) => f.forget(name),
            (None, Some(t)) => { self.saved.insert(name.into(), t.into()); Ok(()) }
            (None, None) => { self.saved.remove(name); Ok(()) }
        }
    }

    fn kept(&mut self, name: &str) -> Option<String> { match &self.folder { Some(f) => f.kept(name), None => self.saved.get(name).cloned() } }

    fn kept_names(&mut self) -> Vec<String> { match &self.folder { Some(f) => f.names(), None => self.saved.keys().cloned().collect() } }
}
