//! One base: a folder of Markdown files, read whole. A page is a file that exists, a link is one that stands in its text.
//! Any other file in the folder is a document: it is kept, named and opened, never read. What it says stands on the page that links to it.
use crate::{bases::Known, system::slashes};
use anyhow::{Context, Result};
use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, HashMap}, fs, hash::{DefaultHasher, Hash, Hasher}, path::{Path, PathBuf}, sync::OnceLock, time::UNIX_EPOCH};
use unicode_normalization::UnicodeNormalization;

/// `wiki.json` in the folder of the base. Every line of it may be left out.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub title: Option<String>,
    /// How this person keeps the base: agents read it before they write.
    pub rules: Option<String>,
    /// Folders and pages that are kept, but not read first: an archive, raw material.
    pub aside: Vec<String>,
    /// Colour groups of the graph: a folder or a page => "#rrggbb". The first that fits wins.
    pub colors: serde_json::Map<String, serde_json::Value>,
    pub index: Option<Index>,
    /// What a page is for, for those that do not say it themselves.
    pub about: HashMap<String, String>,
    /// A folder or a page => after how many days the date in its first paragraph is old.
    pub fresh: BTreeMap<String, i64>,
    /// When the person last went through the whole base, YYYY-MM-DD.
    pub reviewed: Option<String>,
    /// How often to do it, in days.
    pub review: Option<i64>,
}
/// The table of contents the program writes: `wiki-kit index`.
#[derive(Deserialize, Clone, Debug)]
pub struct Index {
    #[serde(default = "index_file")] pub file: String,
    /// A text that goes before the list. Links in it are read from the folder of the index.
    #[serde(default)] pub intro: Option<String>,
}
fn index_file() -> String { "index.md".into() }

#[derive(Debug, Clone, PartialEq)]
pub enum To {
    Page(usize),
    /// A file or a folder that exists: in the base but not a page, or outside of it.
    File(String),
    /// Nothing is there.
    Nothing,
    /// The page is there, the heading is not.
    NoHeading(usize),
}
#[derive(Debug, Clone)]
pub struct Link { pub to: To, pub raw: String, pub text: String, pub line: usize }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section { pub heading: String, pub slug: String, pub line: usize, pub start: usize, pub end: usize }
#[derive(Debug)]
pub struct Page {
    /// From the folder of the base, with `/` on every system.
    pub path: String,
    pub title: String,
    /// The first paragraph, without marks.
    pub lead: String,
    pub summary: Option<String>,
    text: OnceLock<String>,
    file: PathBuf,
    /// The size and the time the file had when it was listed.
    was: (u64, u64),
    /// Where the text begins after the properties.
    pub body: usize,
    pub sections: Vec<Section>,
    pub links: Vec<Link>,
    pub aside: bool,
    pub group: usize,
    pub changed: u64,
}
impl Page {
    /// Read when somebody needs it. The file may have changed since its sections were counted, so parts of it are taken by `part`.
    pub fn text(&self) -> &str { self.text.get_or_init(|| fs::read(&self.file).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()) }
    pub fn part(&self, from: usize, to: usize) -> &str { self.text().get(from..to.max(from)).unwrap_or("") }
}
/// A file of the base that is no page.
#[derive(Debug)]
pub struct Doc {
    pub path: String, pub size: u64, pub changed: u64, pub aside: bool,
    /// Who links to it, each page once: the page, the line, the words of the link.
    pub pages: Vec<(usize, usize, String)>,
    /// A page links to the folder it lies in.
    pub near: bool,
}
#[derive(Debug, Clone)]
pub struct Group { pub name: String, pub color: Option<String> }

pub struct Base {
    pub name: String,
    pub root: PathBuf,
    pub settings: Settings,
    pub pages: Vec<Page>,
    pub docs: Vec<Doc>,
    pub groups: Vec<Group>,
    pub stamp: String,
    by_path: FxHashMap<String, usize>,
}

struct Found { path: String, file: PathBuf, size: u64, changed: u64, page: bool }

fn key(s: &str) -> String { s.nfc().collect() }
fn is_page(name: &str) -> bool { name.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && ["md", "markdown"].contains(&ext.to_ascii_lowercase().as_str())) }
/// Whether a path is this folder or page, or lies in it.
pub fn within(path: &str, place: &str) -> bool {
    let place = place.trim_end_matches('/');
    path == place || path.strip_prefix(place).is_some_and(|rest| rest.starts_with('/'))
}

/// Files that systems and this program leave in a folder.
const OURS: [&str; 3] = ["wiki.json", "Thumbs.db", "desktop.ini"];
/// Files of a folder. What is hidden, installed or built is nobody's writing; a linked folder would lead out.
fn walk(root: &Path) -> Result<Vec<Found>> {
    fn go(dir: &Path, rel: &str) -> std::io::Result<Vec<Found>> {
        let mut all = vec![];
        for e in fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') { continue }
            let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            all.push((e, name, path));
        }
        let one = |(e, name, path): (fs::DirEntry, String, String)| {
            let Ok(kind) = e.file_type() else { return vec![] };
            // A folder that may not be read takes nothing away from the others.
            if kind.is_dir() { return if ["node_modules", "target", "__pycache__"].contains(&name.as_str()) { vec![] } else { go(&e.path(), &path).unwrap_or_default() } }
            if !kind.is_file() || OURS.contains(&name.as_str()) { return vec![] }
            let Ok(m) = e.metadata() else { return vec![] };
            let changed = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64);
            vec![Found { path: key(&path), file: e.path(), size: m.len(), changed, page: is_page(&name) }]
        };
        // Threads pay for themselves in a large folder only.
        Ok(if all.len() < 600 { all.into_iter().flat_map(one).collect() } else { all.into_par_iter().with_min_len(100).flat_map(one).collect() })
    }
    let mut out = go(root, "").with_context(|| root.display().to_string())?;
    out.par_sort_unstable_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}
fn stamp_of(root: &Path, files: &[Found]) -> String {
    let mut h = DefaultHasher::new();
    env!("CARGO_PKG_VERSION").hash(&mut h);
    root.hash(&mut h);
    for f in files { (&f.path, f.size, f.changed).hash(&mut h); }
    for extra in ["wiki.json", ".obsidian/graph.json"] { fs::metadata(root.join(extra)).and_then(|m| m.modified()).ok().hash(&mut h); }
    format!("{:016x}", h.finish())
}
/// Changes whenever a page or a document does. No page is read for it.
pub fn stamp(root: &Path) -> Result<String> { Ok(stamp_of(root, &walk(root)?)) }

impl Base {
    pub fn read(known: &Known) -> Result<Base> {
        let root = known.path.clone();
        let settings: Settings = match fs::read_to_string(root.join("wiki.json")) {
            Ok(s) => serde_json::from_str(&s).with_context(|| root.join("wiki.json").display().to_string())?,
            Err(_) => Settings::default(),
        };
        let files = walk(&root)?;
        let stamp = stamp_of(&root, &files);
        let (files, docs): (Vec<Found>, Vec<Found>) = files.into_iter().partition(|f| f.page);
        let read = pages(&root, &files);
        let mut read: Vec<(Page, Vec<Raw>)> = read.into_iter().map(|(f, p, text)| (Page {
            path: f.path.clone(), title: p.title, lead: p.lead, summary: p.summary, body: p.body, sections: p.sections, links: vec![], group: 0,
            text: text.map_or_else(OnceLock::new, OnceLock::from), file: f.file.clone(), was: (f.size, f.changed), changed: f.changed / 1_000_000, aside: settings.aside.iter().any(|a| within(&f.path, a)),
        }, p.links)).collect();
        let by_path: FxHashMap<String, usize> = read.iter().enumerate().map(|(i, (p, _))| (p.path.clone(), i)).collect();
        // [[Name]] of Obsidian: the page with this name, wherever it lies; the shortest path wins.
        let mut by_name: FxHashMap<String, usize> = FxHashMap::default();
        for (i, (p, _)) in read.iter().enumerate() {
            let short = |x: usize| (read[x].0.path.matches('/').count(), read[x].0.path.len());
            by_name.entry(stem(&p.path).to_lowercase()).and_modify(|x| if short(i) < short(*x) { *x = i }).or_insert(i);
        }
        let slugs: Vec<FxHashSet<&str>> = read.iter().map(|(p, _)| p.sections.iter().map(|s| s.slug.as_str()).collect()).collect();
        let look = Look { root: &root, by_path: &by_path, by_name: &by_name, slugs: &slugs };
        let links: Vec<Vec<Link>> = read.par_iter().enumerate().map(|(i, (p, raw))| raw.iter().map(|r| look.resolve(i, &p.path, r)).collect()).collect();
        for ((p, _), l) in read.iter_mut().zip(links) { p.links = l; }
        let mut pages: Vec<Page> = read.into_iter().map(|(p, _)| p).collect();
        let groups = group(&root, &settings, &mut pages);
        let docs = documents(&root, &settings, docs, &pages);
        Ok(Base { name: known.name.clone(), root, settings, pages, docs, groups, stamp, by_path })
    }

    pub fn title(&self) -> &str { self.settings.title.as_deref().unwrap_or(&self.name) }
    /// The page a person or an agent means: its path in the base, its whole path, its name.
    pub fn page(&self, word: &str) -> Result<usize> {
        let plain = key(word.trim_start_matches("./"));
        let whole = Path::new(word).canonicalize().ok().and_then(|p| p.strip_prefix(&self.root).ok().map(|p| key(&slashes(p))));
        [Some(plain.clone()), Some(format!("{plain}.md")), whole].into_iter().flatten().find_map(|p| self.by_path.get(&p).copied())
            .or_else(|| { let low = plain.to_lowercase(); self.pages.iter().position(|p| stem(&p.path).to_lowercase() == low || p.title.to_lowercase() == low) })
            .with_context(|| l!("There is no page “{word}”", "Страницы «{word}» нет"))
    }
    /// Who links to whom, each pair once, no page to itself.
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let mut out: Vec<_> = self.pages.iter().enumerate().flat_map(|(i, p)| p.links.iter().filter_map(move |l| match l.to { To::Page(j) | To::NoHeading(j) if j != i => Some((i, j)), _ => None })).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}
/// The documents with the pages that link to them.
fn documents(root: &Path, settings: &Settings, files: Vec<Found>, pages: &[Page]) -> Vec<Doc> {
    let mut docs: Vec<Doc> = files.into_iter().map(|f| Doc { aside: settings.aside.iter().any(|a| within(&f.path, a)), path: f.path, size: f.size, changed: f.changed / 1_000_000, pages: vec![], near: false }).collect();
    if docs.is_empty() { return docs }
    let top = format!("{}/", slashes(&fs::canonicalize(root).unwrap_or_else(|_| root.to_owned())));
    let at: FxHashMap<String, usize> = docs.iter().enumerate().map(|(i, d)| (d.path.clone(), i)).collect();
    for (i, p) in pages.iter().enumerate() {
        for l in &p.links {
            let To::File(f) = &l.to else { continue };
            let Some(rel) = f.strip_prefix(&top).map(key) else { continue };
            match at.get(&rel) {
                Some(d) => if docs[*d].pages.iter().all(|x| x.0 != i) { docs[*d].pages.push((i, l.line, l.text.clone())); },
                None => for d in docs.iter_mut().filter(|d| within(&d.path, &rel)) { d.near = true; },
            }
        }
    }
    docs
}
pub fn stem(path: &str) -> &str { let name = path.rsplit('/').next().unwrap_or(path); name.rsplit_once('.').map_or(name, |(s, _)| s) }

// --- Reading one page

#[derive(Serialize, Deserialize)]
struct Raw { to: String, text: String, line: usize, wiki: bool }
/// What a file says, whatever stands around it.
#[derive(Serialize, Deserialize)]
struct Parsed { title: String, lead: String, summary: Option<String>, body: usize, sections: Vec<Section>, links: Vec<Raw> }

fn cache(what: &str, root: &Path) -> PathBuf { let mut h = DefaultHasher::new(); root.hash(&mut h); crate::system::cache_dir().join(format!("{what}-{:016x}.bin", h.finish())) }

/// Pages read before are remembered in the cache by size and time: only what has changed is read. The text comes along when the page was read just now.
fn pages<'a>(root: &Path, files: &'a [Found]) -> Vec<(&'a Found, Parsed, Option<String>)> {
    type Kept = (String, Vec<(String, u64, u64, Parsed)>);
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    let at = cache("pages", root);
    let kept = fs::read(&at).ok().and_then(|b| postcard::from_bytes::<Kept>(&b).ok()).filter(|k| k.0 == VERSION).map(|k| k.1).unwrap_or_default();
    let many = kept.len();
    // Both lists are in the order of paths.
    let mut kept = kept.into_iter().peekable();
    let known: Vec<(&Found, Option<Parsed>)> = files.iter().map(|f| {
        while kept.next_if(|k| k.0 < f.path).is_some() {}
        (f, kept.next_if(|k| k.0 == f.path).filter(|k| (k.1, k.2) == (f.size, f.changed)).map(|k| k.3))
    }).collect();
    let fresh = many != files.len() || known.iter().any(|k| k.1.is_none());
    let read: Vec<(&Found, Parsed, Option<String>)> = known.into_par_iter().filter_map(|(f, p)| {
        if let Some(p) = p { return Some((f, p, None)) }
        // Gone since the folder was listed.
        let text = String::from_utf8_lossy(&fs::read(&f.file).ok()?).into_owned();
        Some((f, parse(&f.path, &text), Some(text)))
    }).collect();
    if fresh {
        #[derive(Serialize)]
        struct Row<'a>(&'a str, u64, u64, &'a Parsed);
        let rows: Vec<Row> = read.iter().map(|(f, p, _)| Row(&f.path, f.size, f.changed, p)).collect();
        // Without a cache the base is only read more slowly.
        if let Ok(b) = postcard::to_stdvec(&(VERSION, rows)) { let _ = crate::system::write_own(&at, &b); }
    }
    read
}

impl Base {
    /// For who reads every page: the texts lie in the cache one after another, because opening thousands of files takes longer than a search.
    /// First the length of the list, then the list, then the texts.
    pub fn texts(&self) {
        type List<P> = (String, Vec<(P, u64, u64, usize)>);
        if self.pages.iter().all(|p| p.text.get().is_some()) { return }
        let at = cache("texts", &self.root);
        let kept = fs::read(&at).ok().and_then(|b| {
            let long = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
            let list: List<String> = postcard::from_bytes(b.get(4..4 + long)?).ok()?;
            (list.0 == env!("CARGO_PKG_VERSION")).then_some((list.1, b, 4 + long))
        });
        let mut old = 0;
        if let Some((list, b, mut from)) = kept {
            let mut found = vec![];
            for (path, size, changed, long) in list {
                match self.by_path.get(&path).map(|i| &self.pages[*i]).filter(|p| p.was == (size, changed)) { Some(p) => found.push((p, from, from + long)), None => old += 1 }
                from += long;
            }
            found.into_par_iter().with_min_len(64).for_each(|(p, a, z)| if p.text.get().is_none() && let Some(t) = b.get(a..z).and_then(|t| std::str::from_utf8(t).ok()) { let _ = p.text.set(t.to_owned()); });
        }
        let read: usize = self.pages.par_iter().filter(|p| p.text.get().is_none()).map(|p| { p.text(); 1 }).sum();
        // A few changed pages are read from their files: writing all the texts again after every edit would cost more.
        if old + read > 8 + self.pages.len() / 100 {
            let list: List<&str> = (env!("CARGO_PKG_VERSION").into(), self.pages.iter().map(|p| (p.path.as_str(), p.was.0, p.was.1, p.text().len())).collect());
            let Ok(head) = postcard::to_stdvec(&list) else { return };
            let mut b = (head.len() as u32).to_le_bytes().to_vec();
            b.extend(head);
            for p in &self.pages { b.extend(p.text().as_bytes()); }
            let _ = crate::system::write_own(&at, &b);
        }
    }
}

pub fn options() -> Options { Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_WIKILINKS | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS }

fn parse(path: &str, text: &str) -> Parsed {
    let starts: Vec<usize> = std::iter::once(0).chain(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1)).collect();
    let line = |at: usize| starts.partition_point(|s| *s <= at);
    let mut raw = vec![];
    let mut sections = vec![Section { heading: String::new(), slug: String::new(), line: 1, start: 0, end: 0 }];
    let (mut title, mut lead, mut body) = (None::<String>, String::new(), 0);
    let mut meta: HashMap<String, String> = HashMap::new();
    let (mut heading, mut paragraph, mut in_meta) = (None::<(HeadingLevel, usize, String)>, false, false);
    let mut open: Vec<(Raw, bool)> = vec![];
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (e, at) in Parser::new_ext(text, options()).into_offset_iter() {
        match e {
            Event::Start(Tag::MetadataBlock(_)) => in_meta = true,
            Event::End(TagEnd::MetadataBlock(_)) => { in_meta = false; body = at.end; }
            Event::Text(t) if in_meta => {
                let mut from = 0;
                for l in t.split_inclusive('\n') {
                    if let Some((k, v)) = l.split_once(':') && !k.starts_with([' ', '-', '#']) { meta.insert(k.trim().to_lowercase(), v.trim().trim_matches(['"', '\'']).into()); }
                    // Obsidian keeps links in properties too.
                    let mut rest = l;
                    while let Some((_, after)) = rest.split_once("[[") && let Some((inside, tail)) = after.split_once("]]") {
                        let (to, name) = inside.split_once('|').unwrap_or((inside, inside));
                        raw.push(Raw { to: to.into(), text: name.into(), line: line(at.start + from), wiki: true });
                        rest = tail;
                    }
                    from += l.len();
                }
            }
            Event::Start(Tag::Heading { level, .. }) => heading = Some((level, at.start, String::new())),
            Event::End(TagEnd::Heading(_)) => if let Some((level, start, words)) = heading.take() {
                let words = words.trim().to_owned();
                if title.is_none() && level == HeadingLevel::H1 { title = Some(words.clone()); }
                let plain = slug(&words);
                let n = seen.entry(plain.clone()).and_modify(|n| *n += 1).or_insert(0);
                let slug = if *n == 0 { plain } else { format!("{plain}-{n}") };
                sections.last_mut().unwrap().end = start;
                sections.push(Section { heading: words, slug, line: line(start), start, end: start });
            },
            Event::Start(Tag::Paragraph) => paragraph = lead.is_empty(),
            Event::End(TagEnd::Paragraph) => paragraph = false,
            Event::Start(Tag::Link { link_type, dest_url, .. }) => open.push((Raw { to: dest_url.into_string(), text: String::new(), line: line(at.start), wiki: matches!(link_type, LinkType::WikiLink { .. }) }, matches!(link_type, LinkType::Autolink | LinkType::Email))),
            Event::Start(Tag::Image { link_type, dest_url, .. }) => open.push((Raw { to: dest_url.into_string(), text: String::new(), line: line(at.start), wiki: matches!(link_type, LinkType::WikiLink { .. }) }, false)),
            Event::End(TagEnd::Link | TagEnd::Image) => if let Some((r, outer)) = open.pop() && !outer { raw.push(r); },
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, _, words)) = &mut heading { words.push_str(&t); }
                if paragraph { lead.push_str(&t); }
                for (r, _) in &mut open { r.text.push_str(&t); }
            }
            Event::SoftBreak | Event::HardBreak if paragraph => lead.push(' '),
            _ => {}
        }
    }
    sections.last_mut().unwrap().end = text.len();
    let title = meta.get("title").filter(|t| !t.is_empty()).cloned().or(title).filter(|t| !t.is_empty()).unwrap_or_else(|| stem(path).to_owned());
    let summary = meta.remove("summary").or_else(|| meta.remove("description")).filter(|s| !s.is_empty());
    Parsed { title, lead: lead.trim().into(), summary, body, sections, links: raw }
}

/// The address of a heading, as GitHub makes it.
pub fn slug(heading: &str) -> String {
    heading.to_lowercase().chars().filter_map(|c| if c == ' ' { Some('-') } else if c.is_alphanumeric() || c == '-' || c == '_' { Some(c) } else { None }).collect()
}

// --- Where a link leads

struct Look<'a> { root: &'a Path, by_path: &'a FxHashMap<String, usize>, by_name: &'a FxHashMap<String, usize>, slugs: &'a [FxHashSet<&'a str>] }

/// `a/b/../c` => `a/c`. None: it leads out of the base.
fn join(dir: &str, rel: &str) -> Option<String> {
    let mut out: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in rel.split('/') { match p { "" | "." => {} ".." => { out.pop()?; } p => out.push(p) } }
    Some(out.join("/"))
}
/// `https:`, `mailto:`, `obsidian:`: an address, not a file. One letter is a disk of Windows.
fn is_address(s: &str) -> bool { s.starts_with("//") || s.split_once(':').is_some_and(|(p, _)| p.len() > 1 && p.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))) }

impl Look<'_> {
    fn resolve(&self, own: usize, path: &str, r: &Raw) -> Link {
        Link { to: self.to(own, path, r), raw: r.to.clone(), text: if r.text.is_empty() { r.to.clone() } else { r.text.clone() }, line: r.line }
    }
    fn to(&self, own: usize, path: &str, r: &Raw) -> To {
        if is_address(&r.to) && !r.wiki { return To::File(r.to.clone()) }
        let (file, anchor) = r.to.split_once('#').unwrap_or((&r.to, ""));
        let clean = if r.wiki { file.trim().to_owned() } else { percent_encoding::percent_decode_str(file.split('?').next().unwrap_or("")).decode_utf8_lossy().into_owned() };
        let clean = key(&clean);
        if clean.is_empty() { return self.at(own, anchor, r.wiki) }
        let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
        // As Markdown reads it, from the page; as Obsidian does, from the top.
        let places = if clean.starts_with('/') || r.wiki { [join("", &clean), join(dir, &clean)] } else { [join(dir, &clean), join("", &clean)] };
        for p in places.iter().flatten() {
            for name in [p.clone(), format!("{p}.md")] { if let Some(&i) = self.by_path.get(&name) { return self.at(i, anchor, r.wiki) } }
        }
        if r.wiki && !clean.contains('/') && let Some(&i) = self.by_name.get(&clean.strip_suffix(".md").unwrap_or(&clean).to_lowercase()) { return self.at(i, anchor, true) }
        if r.wiki && clean.contains('/') {
            let tail = format!("/{}.md", clean.strip_suffix(".md").unwrap_or(&clean));
            if let Some((_, &i)) = self.by_path.iter().filter(|(p, _)| p.ends_with(&tail)).min_by_key(|(p, _)| (p.len(), p.as_str())) { return self.at(i, anchor, true) }
        }
        let from = self.root.join(dir);
        let mut disk = vec![];
        if let Some(rest) = clean.strip_prefix("~/") { disk.push(crate::system::home().join(rest)); }
        if Path::new(&clean).is_absolute() { disk.push(PathBuf::from(&clean)); }
        disk.extend([from.join(&clean), self.root.join(clean.trim_start_matches('/'))]);
        match disk.into_iter().find(|p| p.exists()) { Some(p) => To::File(slashes(&fs::canonicalize(&p).unwrap_or(p))), None => To::Nothing }
    }
    fn at(&self, i: usize, anchor: &str, wiki: bool) -> To {
        let anchor = percent_encoding::percent_decode_str(anchor).decode_utf8_lossy();
        // `#^id` is a paragraph of Obsidian, `#a#b` a heading under a heading.
        if anchor.is_empty() || anchor.starts_with('^') { return To::Page(i) }
        let last = anchor.rsplit('#').next().unwrap_or("");
        let have = &self.slugs[i];
        let wanted = key(&anchor).to_lowercase();
        if have.contains(wanted.as_str()) || have.contains(slug(last).as_str()) || wiki && have.iter().any(|h| *h == slug(last)) { To::Page(i) } else { To::NoHeading(i) }
    }
}

// --- Groups: the colours of the graph

fn group(root: &Path, settings: &Settings, pages: &mut [Page]) -> Vec<Group> {
    let mut rules: Vec<(String, String)> = settings.colors.iter().filter_map(|(k, v)| Some((k.trim_end_matches('/').to_owned(), v.as_str()?.to_owned()))).filter(|(_, c)| is_color(c)).collect();
    if rules.is_empty() { rules = obsidian(root); }
    let mut groups = vec![Group { name: String::new(), color: None }];
    if !rules.is_empty() {
        groups.extend(rules.iter().map(|(name, color)| Group { name: name.clone(), color: Some(color.clone()) }));
        for p in pages.iter_mut() { p.group = rules.iter().position(|(r, _)| within(&p.path, r)).map_or(0, |i| i + 1); }
    } else {
        // Folders of the top; one that holds most of the base says little, so its own folders stand for it.
        let top = |p: &str| p.split_once('/').map(|(a, _)| a.to_owned());
        let mut many: HashMap<String, usize> = HashMap::new();
        for p in pages.iter() { if let Some(t) = top(&p.path) { *many.entry(t).or_default() += 1; } }
        let wide = many.iter().find(|(_, n)| **n * 2 > pages.len()).map(|(t, _)| t.clone());
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        let names: Vec<Option<String>> = pages.iter().map(|p| {
            let t = top(&p.path)?;
            if Some(&t) != wide.as_ref() { return Some(t) }
            Some(match p.path[t.len() + 1..].split_once('/') { Some((sub, _)) => format!("{t}/{sub}"), None => t })
        }).collect();
        for n in names.iter().flatten() { at.entry(n.clone()).or_insert(0); }
        for (i, (name, slot)) in at.iter_mut().enumerate() { *slot = i + 1; groups.push(Group { name: name.clone(), color: None }); }
        for (p, n) in pages.iter_mut().zip(names) { p.group = n.map_or(0, |n| at[&n]); }
    }
    groups
}
fn is_color(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()) }
/// The colours a person has already given in Obsidian: groups by a folder.
fn obsidian(root: &Path) -> Vec<(String, String)> {
    let read = || -> Option<serde_json::Value> { serde_json::from_str(&fs::read_to_string(root.join(".obsidian/graph.json")).ok()?).ok() };
    let Some(v) = read() else { return vec![] };
    v["colorGroups"].as_array().into_iter().flatten().filter_map(|g| {
        let place = g["query"].as_str()?.trim().strip_prefix("path:")?.trim().trim_matches('"').trim_end_matches('/').to_owned();
        Some((place, format!("#{:06x}", g["color"]["rgb"].as_u64()? & 0xff_ffff))).filter(|(p, _)| !p.is_empty() && !p.contains(['"', '*']))
    }).collect()
}

/// A line without the marks of Markdown.
pub fn plain(line: &str) -> String {
    let mut s = String::new();
    let row = line.trim_start().starts_with('|');
    for e in Parser::new_ext(line, options() - Options::ENABLE_YAML_STYLE_METADATA_BLOCKS) { match e { Event::Text(t) | Event::Code(t) | Event::InlineHtml(t) => s.push_str(&t), Event::SoftBreak => s.push(' '), _ => {} } }
    // A row alone is no table for the parser.
    if row { s = s.trim().trim_matches('|').split('|').map(str::trim).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" · "); }
    s.trim().to_owned()
}
