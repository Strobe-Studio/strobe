//! Takes the types out of TypeScript and puts spaces in their place, so that all that is left stays on its line and
//! column. No source maps are needed: an error anywhere points into the user's own file.
use serde::Serialize;
use std::ops::Range;
use std::sync::{Arc, Mutex};
use swc_common::errors::{DiagnosticBuilder, Emitter, Handler};
use swc_common::sync::Lrc;
use swc_common::{BytePos, FileName, GLOBALS, Globals, SourceMap, Span, Spanned};
use swc_ecma_ast::*;
use swc_ecma_parser::{EsSyntax, Syntax, TsSyntax, with_file_parser};
use swc_ecma_visit::{Visit, VisitWith};
use swc_ts_fast_strip::{Options, operate};

/// A mistake in a file. Lines and columns count from 1. Columns count UTF-16 units, as editors do: an "ä" is one,
/// most emoji are two.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Wrong { pub path: String, pub line: u32, pub column: u32, pub says: String }

/// The line that makes chance repeatable. Imports count from the start wherever they are written, so it stands at the
/// end, where it moves nothing.
const GAME_MATH: &str = "import { gameMath as Math } from \"strobe\";\n";

const JSX: &str = "Not known here. Pictures are clips.";
/// What a message of the parser has in it, and what we say instead.
const WORDS: &[(&str, &str)] = &[
    ("TypeScript enum is", "`enum` makes code of its own. Use a union of words: `type Mood = \"calm\" | \"angry\"`."),
    ("TypeScript parameter property", "Write the field above and set it in the constructor."),
    ("TypeScript namespace", "Use a file and `import`."),
    ("TypeScript import equals", "Use a file and `import`."),
    ("The angle-bracket syntax", "Write `x as any`."),
];

/// The JavaScript of a TypeScript file, with every word where it was. A `.js` file is only looked through for mistakes.
/// Where the file uses `Math.random`, a line at the end brings the game's own, which can be repeated.
pub fn strip(path: &str, source: &str) -> Result<String, Vec<Wrong>> { read(path, source).map(|c| c.text) }

/// A file without its types, and what modules.rs wants to know about it. All places are bytes in `text`.
pub(crate) struct Code { pub text: String,
    /// The words that name other modules, with their quotes, in the order they are written.
    pub words: Vec<(Range<usize>, String)>,
    /// What it takes from which module: where that stands, the module's word and the name.
    pub takes: Vec<(usize, String, String)>,
    /// The `default` export, if there is one: where it is, and whether it is a class.
    pub default: Option<(usize, bool)> }

pub(crate) fn read(path: &str, source: &str) -> Result<Code, Vec<Wrong>> {
    // Some editors put this mark in front of a file. It is no part of the code.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let ending = path.rsplit('.').next().unwrap_or("").to_lowercase();
    if matches!(ending.as_str(), "tsx" | "jsx") { return Err(vec![wrong(path, source, 0, JSX.into())]) }
    let mut text = if ending == "js" { source.to_owned() } else { without_types(path, source)? };
    let es = Syntax::Es(EsSyntax { import_attributes: true, ..Default::default() });
    let (module, start) = parse(&text, es).map_err(|found| mistakes(path, &text, found))?;
    let mut look = Look { start, ..Default::default() };
    module.visit_with(&mut look);
    look.words.sort_by_key(|w| w.0.start);
    let default = default(&module).map(|(span, class)| (look.at(span), class));
    if look.random && !look.own {
        if !text.is_empty() && !text.ends_with('\n') { text.push('\n'); }
        text += GAME_MATH;
    }
    Ok(Code { text, words: look.words, takes: look.takes, default })
}

/// A mistake at a place, in bytes, of a file.
pub(crate) fn wrong(path: &str, text: &str, at: usize, says: String) -> Wrong {
    let mut end = at.min(text.len());
    while !text.is_char_boundary(end) { end -= 1; }
    let before = &text[..end];
    // A line ends with \n, \r\n or an \r alone.
    let lines = before.bytes().enumerate().filter(|(i, b)| *b == b'\n' || *b == b'\r' && text.as_bytes().get(i + 1) != Some(&b'\n')).count();
    let line = &before[before.rfind(['\n', '\r']).map_or(0, |i| i + 1)..];
    Wrong { path: path.into(), line: lines as u32 + 1, column: line.encode_utf16().count() as u32 + 1, says }
}

/// Where something is wrong, in bytes, and what.
type Found = Vec<(usize, String)>;

fn mistakes(path: &str, text: &str, mut found: Found) -> Vec<Wrong> {
    // JSX gives messages about something else, so see whether the file could be read with it.
    if let Ok((module, start)) = parse(text, Syntax::Typescript(TsSyntax { tsx: true, ..Default::default() })) {
        let mut jsx = Jsx(None);
        module.visit_with(&mut jsx);
        if let Some(at) = jsx.0 { found = vec![((at.0 - start.0) as usize, JSX.into())]; }
    }
    let mut all: Vec<_> = found.into_iter().map(|(at, says)| wrong(path, text, at, says)).collect();
    all.sort();
    all.dedup();
    all
}

/// Keeps what the parser says instead of printing it.
struct Keep(Arc<Mutex<Vec<(Option<BytePos>, String)>>>);
impl Emitter for Keep {
    fn emit(&mut self, d: &mut DiagnosticBuilder<'_>) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push((d.span.primary_span().map(|s| s.lo), d.message()));
    }
}

fn without_types(path: &str, source: &str) -> Result<String, Vec<Wrong>> {
    let cm: Lrc<SourceMap> = Default::default();
    let kept = Arc::new(Mutex::new(vec![]));
    let handler = Handler::with_emitter(true, false, Box::new(Keep(kept.clone())));
    // Every file is a module, also one that imports nothing.
    let options = Options { module: Some(true), ..Default::default() };
    let done = GLOBALS.set(&Globals::new(), || operate(&cm, &handler, source.to_owned(), options));
    let failed = match done { Ok(out) => return Ok(out.code), Err(e) => e };
    let start = cm.files().first().map_or(BytePos(0), |f| f.start_pos);
    let mut found: Found = std::mem::take(&mut *kept.lock().unwrap_or_else(|e| e.into_inner())).into_iter().map(|(at, says)| {
        let ours = WORDS.iter().find(|(theirs, _)| says.starts_with(theirs)).map(|(_, ours)| ours.to_string());
        (at.map_or(0, |at| at.0.saturating_sub(start.0) as usize), ours.unwrap_or(says))
    }).collect();
    if found.is_empty() { found.push((0, failed.message)); }
    Err(mistakes(path, source, found))
}

struct Jsx(Option<BytePos>);
impl Visit for Jsx {
    fn visit_jsx_element(&mut self, n: &JSXElement) { self.0.get_or_insert(n.span.lo); }
    fn visit_jsx_fragment(&mut self, n: &JSXFragment) { self.0.get_or_insert(n.span.lo); }
}

/// The parsed file, and where its first byte is counted from.
fn parse(text: &str, syntax: Syntax) -> Result<(swc_ecma_ast::Module, BytePos), Found> {
    let cm: Lrc<SourceMap> = Default::default();
    let file = cm.new_source_file(FileName::Anon.into(), text.to_owned());
    let mut errors = vec![];
    let done = with_file_parser(&file, syntax, EsVersion::latest(), None, &mut errors, |p| p.parse_module());
    let module = match done { Ok(m) if errors.is_empty() => return Ok((m, file.start_pos)), other => other };
    errors.extend(module.err());
    Err(errors.into_iter().map(|e| (e.span().lo.0.saturating_sub(file.start_pos.0) as usize, e.kind().msg().into_owned())).collect())
}

/// Goes through a file for the names of modules and for `Math`.
#[derive(Default)]
struct Look { start: BytePos, words: Vec<(Range<usize>, String)>, takes: Vec<(usize, String, String)>,
    /// It uses `Math.random`.
    random: bool,
    /// It has a `Math` of its own at the top, beside which another could not be imported.
    own: bool,
    /// How many functions and blocks we are in.
    functions: u32, blocks: u32 }

impl Look {
    fn at(&self, span: Span) -> usize { (span.lo.0 - self.start.0) as usize }
    fn word(&mut self, span: Span, word: String) { let at = self.at(span); self.words.push((at..at + (span.hi.0 - span.lo.0) as usize, word)); }
    fn take(&mut self, span: Span, from: &Str, name: String) { let at = self.at(span); self.takes.push((at, from.value.to_string_lossy().into_owned(), name)); }
    fn deeper(&mut self, functions: u32, inside: impl FnOnce(&mut Self)) {
        self.functions += functions;
        self.blocks += 1;
        inside(self);
        self.functions -= functions;
        self.blocks -= 1;
    }
    fn names(&mut self, name: &Ident) { self.own |= self.blocks == 0 && &*name.sym == "Math"; }
}

fn named(n: &ModuleExportName) -> String { match n { ModuleExportName::Ident(i) => i.sym.to_string(), ModuleExportName::Str(s) => s.value.to_string_lossy().into_owned() } }

fn is_math(e: &Expr) -> bool { matches!(e, Expr::Ident(i) if &*i.sym == "Math") }

impl Visit for Look {
    fn visit_import_decl(&mut self, n: &ImportDecl) {
        self.word(n.src.span, n.src.value.to_string_lossy().into_owned());
        for s in &n.specifiers { self.names(match s { ImportSpecifier::Named(s) => &s.local, ImportSpecifier::Default(s) => &s.local, ImportSpecifier::Namespace(s) => &s.local }); }
        for s in &n.specifiers {
            match s {
                ImportSpecifier::Named(s) => self.take(s.span, &n.src, s.imported.as_ref().map_or_else(|| s.local.sym.to_string(), named)),
                ImportSpecifier::Default(s) => self.take(s.span, &n.src, "default".into()),
                ImportSpecifier::Namespace(_) => {}
            }
        }
    }
    fn visit_named_export(&mut self, n: &NamedExport) {
        let Some(src) = &n.src else { return };
        self.word(src.span, src.value.to_string_lossy().into_owned());
        for s in &n.specifiers { if let ExportSpecifier::Named(s) = s { self.take(s.span, src, named(&s.orig)); } }
    }
    fn visit_export_all(&mut self, n: &ExportAll) { self.word(n.src.span, n.src.value.to_string_lossy().into_owned()); }
    fn visit_call_expr(&mut self, n: &CallExpr) {
        if let (Callee::Import(_), Some(first)) = (&n.callee, n.args.first()) && let Expr::Lit(Lit::Str(s)) = &*first.expr { self.word(s.span, s.value.to_string_lossy().into_owned()); }
        n.visit_children_with(self);
    }

    fn visit_member_expr(&mut self, n: &MemberExpr) {
        self.random |= is_math(&n.obj) && match &n.prop {
            MemberProp::Ident(i) => &*i.sym == "random",
            MemberProp::Computed(c) => matches!(&*c.expr, Expr::Lit(Lit::Str(s)) if s.value.to_string_lossy() == "random"),
            MemberProp::PrivateName(_) => false,
        };
        n.visit_children_with(self);
    }
    fn visit_var_declarator(&mut self, n: &VarDeclarator) {
        // const { random } = Math;
        if let (Pat::Object(o), Some(from)) = (&n.name, &n.init) && is_math(from) {
            self.random |= o.props.iter().any(|p| match p {
                ObjectPatProp::KeyValue(p) => matches!(&p.key, PropName::Ident(i) if &*i.sym == "random"),
                ObjectPatProp::Assign(p) => &*p.key.sym == "random",
                ObjectPatProp::Rest(_) => true,
            });
        }
        n.visit_children_with(self);
    }

    fn visit_var_decl(&mut self, n: &VarDecl) {
        // A `var` belongs to the whole file, also from inside a block.
        let blocks = self.blocks;
        if n.kind == VarDeclKind::Var && self.functions == 0 { self.blocks = 0; }
        for d in &n.decls { let mut names = Names(vec![]); d.name.visit_with(&mut names); for i in &names.0 { self.names(i); } }
        self.blocks = blocks;
        n.visit_children_with(self);
    }
    fn visit_fn_decl(&mut self, n: &FnDecl) { self.names(&n.ident); n.visit_children_with(self); }
    fn visit_class_decl(&mut self, n: &ClassDecl) { self.names(&n.ident); n.visit_children_with(self); }
    fn visit_export_default_decl(&mut self, n: &ExportDefaultDecl) {
        if let DefaultDecl::Class(ClassExpr { ident: Some(i), .. }) | DefaultDecl::Fn(FnExpr { ident: Some(i), .. }) = &n.decl { self.names(i); }
        n.visit_children_with(self);
    }

    fn visit_function(&mut self, n: &Function) { self.deeper(1, |s| n.visit_children_with(s)); }
    fn visit_arrow_expr(&mut self, n: &ArrowExpr) { self.deeper(1, |s| n.visit_children_with(s)); }
    fn visit_class(&mut self, n: &Class) { self.deeper(1, |s| n.visit_children_with(s)); }
    fn visit_block_stmt(&mut self, n: &BlockStmt) { self.deeper(0, |s| n.visit_children_with(s)); }
    fn visit_switch_stmt(&mut self, n: &SwitchStmt) { self.deeper(0, |s| n.visit_children_with(s)); }
    fn visit_for_stmt(&mut self, n: &ForStmt) { self.deeper(0, |s| n.visit_children_with(s)); }
    fn visit_for_in_stmt(&mut self, n: &ForInStmt) { self.deeper(0, |s| n.visit_children_with(s)); }
    fn visit_for_of_stmt(&mut self, n: &ForOfStmt) { self.deeper(0, |s| n.visit_children_with(s)); }
}

/// The names a pattern makes, not those in its default values.
struct Names(Vec<Ident>);
impl Visit for Names {
    fn visit_binding_ident(&mut self, n: &BindingIdent) { self.0.push(n.id.clone()); }
    fn visit_assign_pat_prop(&mut self, n: &AssignPatProp) { self.0.push(n.key.id.clone()); }
    fn visit_expr(&mut self, _: &Expr) {}
}

/// The `default` export of a file, and whether it is a class.
fn default(module: &swc_ecma_ast::Module) -> Option<(Span, bool)> {
    module.body.iter().find_map(|item| {
        let ModuleItem::ModuleDecl(d) = item else { return None };
        match d {
            ModuleDecl::ExportDefaultDecl(d) => Some((d.span, matches!(d.decl, DefaultDecl::Class(_)))),
            ModuleDecl::ExportDefaultExpr(d) => Some((d.span, class(module, &d.expr))),
            ModuleDecl::ExportNamed(n) => n.specifiers.iter().find_map(|s| {
                // `export { default } from "./x"` is not looked into, and is no class here.
                let ExportSpecifier::Named(s) = s else { return None };
                (named(s.exported.as_ref().unwrap_or(&s.orig)) == "default").then(|| (s.span, n.src.is_none() && called(module, &named(&s.orig))))
            }),
            _ => None,
        }
    })
}

fn class(module: &swc_ecma_ast::Module, e: &Expr) -> bool {
    match e { Expr::Class(_) => true, Expr::Paren(p) => class(module, &p.expr), Expr::Ident(i) => called(module, &i.sym), _ => false }
}

/// Whether a name stands for a class at the top of the file.
fn called(module: &swc_ecma_ast::Module, name: &str) -> bool {
    module.body.iter().any(|item| {
        let decl = match item { ModuleItem::Stmt(Stmt::Decl(d)) => d, ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(d)) => &d.decl, _ => return false };
        match decl {
            Decl::Class(c) => &*c.ident.sym == name,
            Decl::Var(v) => v.decls.iter().any(|d| matches!(&d.name, Pat::Ident(i) if &*i.id.sym == name) && matches!(d.init.as_deref(), Some(Expr::Class(_)))),
            _ => false,
        }
    })
}
