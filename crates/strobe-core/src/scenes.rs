//! The scenes that are open. One is current: commands go to it, and the stage shows it.
use crate::{Drawing, Editor, Project};
use std::path::Path;

pub struct Scenes {
    /// What scenes that are opened from now on draw with.
    pub drawing: Drawing,
    project: Project, open: Vec<Editor>, current: Option<usize>,
}

impl Scenes {
    pub fn new(project: Project) -> Self { Scenes { drawing: Drawing::default(), project, open: vec![], current: None } }
    pub fn project(&self) -> &Project { &self.project }
    pub fn current(&self) -> Option<&Editor> { self.open.get(self.current?) }
    pub fn current_mut(&mut self) -> Option<&mut Editor> { self.open.get_mut(self.current?) }
    /// An open scene, current or not.
    pub fn get(&self, path: &str) -> Option<&Editor> { self.open.get(self.find(path)?) }
    fn find(&self, path: &str) -> Option<usize> { self.open.iter().position(|e| Path::new(&e.path) == Path::new(path)) }

    /// Makes a scene current. One that was open keeps its undo steps, and picks up what others
    /// wrote to its file. The answer says what went wrong with that, when something did.
    pub fn open(&mut self, path: &str) -> Result<Option<String>, String> {
        let (i, wrong) = match self.find(path) {
            Some(i) => (i, self.open[i].back().err()),
            None => { self.open.push(Editor::open(self.project.clone(), path, self.drawing.clone())?); (self.open.len() - 1, None) }
        };
        if self.current != Some(i) && let Some(e) = self.current_mut() { e.leave(); }
        self.current = Some(i);
        Ok(wrong)
    }

    /// Lets go of a scene and its undo steps. After closing the current one, none is current.
    pub fn close(&mut self, path: &str) -> Result<(), String> {
        let Some(i) = self.find(path) else { return Ok(()) };
        if self.open[i].dirty() { return Err(format!("{path} has changes that are not saved. Save it first.")) }
        self.open.remove(i);
        self.current = match self.current { Some(c) if c == i => None, Some(c) if c > i => Some(c - 1), c => c };
        Ok(())
    }
}
