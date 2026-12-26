//! What the windows ask, the tab in Herdr and the page in the browser alike: one question in JSON, one answer.
//! Answers hold facts, the window finds the words for them.
use crate::{base::{self, Base, To}, bases::{Bases, Known}, check, graph, search, system};
use anyhow::{Context, Result, bail};
use pulldown_cmark::{CowStr, Event, LinkType, Parser, Tag, TagEnd};
use serde_json::{Value, json};
use std::{fs, path::Path, sync::{Arc, Mutex}};

/// A base stays in memory between questions of the browser; one question of the tab is one process.
#[derive(Default)]
pub struct Memory { last: Mutex<Option<Arc<Base>>> }
impl Memory {
    fn base(&self, known: &Known) -> Result<Arc<Base>> {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(b) = &*last && b.root == known.path && b.name == known.name && b.stamp == base::stamp(&known.path)? { return Ok(b.clone()) }
        let b = Arc::new(Base::read(known)?);
        *last = Some(b.clone());
        Ok(b)
    }
}
fn word<'a>(q: &'a Value, name: &str) -> Option<&'a str> { q[name].as_str().filter(|s| !s.is_empty()) }

pub fn answer(memory: &Memory, q: &Value) -> Result<Value> {
    let what = word(q, "ask").context("ask")?;
    let mut bases = Bases::read()?;
    match what {
        "add" => { bases.add(word(q, "path").context("path")?, None)?; bases.save()?; return Ok(json!({ "done": true })) }
        "use" => { bases.choose(word(q, "name").context("name")?)?; bases.save()?; return Ok(json!({ "done": true })) }
        "drop" => { bases.drop(word(q, "name").context("name")?)?; bases.save()?; return Ok(json!({ "done": true })) }
        _ => {}
    }
    let list = |now: Option<&str>| bases.bases.iter().map(|b| json!({ "name": b.name, "path": b.path, "short": system::short(&b.path), "current": Some(b.name.as_str()) == now, "gone": !b.path.is_dir() })).collect::<Vec<_>>();
    let known = match word(q, "base") { Some(n) => bases.find(Some(n))?, None => match bases.current() { Some(b) => b.clone(), None => return Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "bases": [], "none": true })) } };
    if what == "look" {
        if !known.path.is_dir() { return Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "bases": list(Some(&known.name)), "gone": known.name })) }
        if let Some(have) = word(q, "have") && have == key(&bases, &known, &base::stamp(&known.path)?) { return Ok(json!({ "same": true })) }
    }
    let b = memory.base(&known)?;
    Ok(match what {
        "look" => look(&b, list(Some(&known.name)), key(&bases, &known, &b.stamp))?,
        "graph" => { let g = graph::graph(&b); json!({ "shape": g.shape, "at": g.at.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<_>>(), "size": g.size.iter().map(|s| (s * 10.0).round() / 10.0).collect::<Vec<_>>() }) }
        "page" => page(&b, b.page(word(q, "path").context("path")?)?, q["html"] == true),
        "search" => found(&b, word(q, "words").unwrap_or(""), q["limit"].as_u64().unwrap_or(40) as usize, q["aside"] != false),
        _ => bail!("ask: {what}"),
    })
}
/// The base and the list of bases together: either may change.
fn key(bases: &Bases, known: &Known, stamp: &str) -> String { format!("{stamp}/{}/{}", known.name, bases.bases.len()) }

fn look(b: &Base, bases: Vec<Value>, stamp: String) -> Result<Value> {
    let edges = b.edges();
    let mut links = vec![0; b.pages.len()];
    for (x, y) in &edges { links[*x] += 1; links[*y] += 1; }
    let c = check::check(b)?;
    let mut many = vec![0; b.groups.len()];
    // A legend counts what stands on the graph.
    for p in b.pages.iter().filter(|p| !p.aside) { many[p.group] += 1; }
    Ok(json!({
        "version": env!("CARGO_PKG_VERSION"), "stamp": stamp, "shape": graph::shape(b, &edges), "bases": bases,
        "base": { "name": b.name, "title": b.title(), "path": b.root, "short": system::short(&b.root) },
        // A row a page: path, title, group, links, 1 for what is kept aside, when it changed in ms.
        "pages": b.pages.iter().enumerate().map(|(i, p)| json!([p.path, p.title, p.group, links[i], u8::from(p.aside), p.changed])).collect::<Vec<_>>(),
        "groups": b.groups.iter().zip(many).map(|(g, n)| json!({ "name": g.name, "color": g.color, "count": n })).collect::<Vec<_>>(),
        "edges": edges.iter().flat_map(|e| [e.0, e.1]).collect::<Vec<_>>(),
        "broken": c.broken.iter().map(|x| json!([x.page, x.line, x.link, u8::from(x.heading)])).collect::<Vec<_>>(),
        "alone": c.alone, "loose": c.loose,
        // A row a document: path, size, when it changed in ms, the page that tells about it or -1, 1 for what is kept aside.
        "files": b.docs.iter().map(|d| json!([d.path, d.size, d.changed, d.pages.first().map_or(-1, |x| x.0 as i64), u8::from(d.aside)])).collect::<Vec<_>>(),
        "old": c.old, "index": c.index, "review": c.review,
    }))
}

fn page(b: &Base, i: usize, html: bool) -> Value {
    let p = &b.pages[i];
    let row = |j: usize, line: usize, words: String| json!({ "path": b.pages[j].path, "title": b.pages[j].title, "group": b.pages[j].group, "line": line, "words": words });
    // Each neighbour once, in the order of the text, with the line that names it.
    let mut out: Vec<(usize, Value)> = vec![];
    for l in &p.links { if let To::Page(j) | To::NoHeading(j) = l.to && j != i && out.iter().all(|(x, _)| *x != j) { out.push((j, row(j, l.line, String::new()))); } }
    let into: Vec<Value> = b.pages.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(j, q)| {
        let l = q.links.iter().find(|l| matches!(l.to, To::Page(x) | To::NoHeading(x) if x == i))?;
        Some(row(j, l.line, short(&base::plain(q.text().lines().nth(l.line - 1).unwrap_or("")))))
    }).collect();
    let files: Vec<Value> = { let mut seen = std::collections::HashSet::new(); p.links.iter().filter_map(|l| match &l.to { To::File(f) if Path::new(f).is_absolute() && seen.insert(f) => Some(json!({ "path": f, "short": system::short(Path::new(f)), "words": l.text, "inside": inside(&b.root, f) })), _ => None }).collect() };
    let broken: Vec<Value> = p.links.iter().filter(|l| matches!(l.to, To::Nothing | To::NoHeading(_))).map(|l| json!([l.line, l.raw, u8::from(matches!(l.to, To::NoHeading(_)))])).collect();
    let mut v = json!({
        "path": p.path, "file": b.root.join(&p.path), "title": p.title, "group": p.group, "aside": p.aside, "changed": p.changed, "body": p.part(0, p.body).matches('\n').count(),
        "out": out.into_iter().map(|o| o.1).collect::<Vec<_>>(), "in": into, "files": files, "broken": broken,
    });
    if html { v["html"] = draw(b, i).into(); } else { v["parts"] = leading(b, i).into(); }
    v
}
/// Its path in the base, when it lies there.
fn inside(root: &Path, f: &str) -> Option<String> { f.strip_prefix(&format!("{}/", system::slashes(&fs::canonicalize(root).ok()?))).map(str::to_owned) }
fn short(s: &str) -> String { if s.chars().count() > 220 { format!("{}…", s.chars().take(220).collect::<String>()) } else { s.to_owned() } }

/// The address the windows understand: `page:a/b.md#heading`, `file:/…`; what is broken leads nowhere.
fn lead(b: &Base, i: usize, raw: &str, wiki: bool) -> String {
    let found = b.pages[i].links.iter().find(|l| l.raw == raw);
    let anchor = raw.split_once('#').map(|(_, a)| format!("#{}", if wiki { base::slug(a.rsplit('#').next().unwrap_or(a)) } else { a.to_owned() })).unwrap_or_default();
    match found.map(|l| &l.to) {
        Some(To::Page(j)) => format!("page:{}{anchor}", path_of(&b.pages[*j].path)),
        Some(To::NoHeading(j)) => format!("page:{}", path_of(&b.pages[*j].path)),
        Some(To::File(f)) if Path::new(f).is_absolute() => format!("file:{}", path_of(f)),
        Some(To::Nothing) => "none:".into(),
        _ => raw.to_owned(),
    }
}
/// Spaces and brackets would end a link of Markdown.
fn path_of(p: &str) -> String { p.replace('%', "%25").replace(' ', "%20").replace('(', "%28").replace(')', "%29").replace('#', "%23").replace('<', "%3C").replace('>', "%3E") }

/// The text for a window that draws Markdown itself, by headings, with links as `lead` writes them. Lines stay in their places, so a line is found by its number.
fn leading(b: &Base, i: usize) -> Vec<Value> {
    let p = &b.pages[i];
    let text = p.text();
    let mut cuts: Vec<(usize, usize, String)> = vec![];
    let mut open: Vec<(std::ops::Range<usize>, String, bool)> = vec![];
    for (e, at) in Parser::new_ext(text, base::options()).into_offset_iter() {
        match e {
            Event::Start(Tag::Link { link_type, dest_url, .. } | Tag::Image { link_type, dest_url, .. }) if !matches!(link_type, LinkType::Autolink | LinkType::Email) => {
                let wiki = matches!(link_type, LinkType::WikiLink { .. });
                open.push((at, lead(b, i, &dest_url, wiki), wiki));
            }
            Event::End(TagEnd::Link | TagEnd::Image) if open.last().is_some_and(|o| o.0 == at) => {
                let (range, to, wiki) = open.pop().unwrap();
                let whole = &text[range.clone()];
                if wiki {
                    let inside = whole.trim_start_matches('!').trim_start_matches("[[").trim_end_matches("]]");
                    let name = inside.split_once('|').map_or(inside, |(_, n)| n);
                    cuts.push((range.start, range.end, format!("[{}]({to})", name.trim())));
                } else if whole.starts_with('!') {
                } else if whole.ends_with(')') && let Some(k) = whole.rfind("](") {
                    cuts.push((range.start + k + 2, range.end - 1, to));
                } else if let Some(k) = whole.rfind("][").or(whole.rfind(']')) {
                    // The address stands at the foot of the page, and the page is shown in parts.
                    cuts.push((range.start + k, range.end, format!("]({to})")));
                }
            }
            _ => {}
        }
    }
    cuts.sort_by_key(|c| c.0);
    // A heading in a quote or a list is a part of it.
    let starts: Vec<&base::Section> = p.sections.iter().filter(|s| s.start == 0 || text[..s.start].ends_with('\n')).collect();
    let mut cuts = cuts.into_iter().peekable();
    starts.iter().enumerate().filter_map(|(n, s)| {
        let (mut from, to) = (s.start.max(p.body), starts.get(n + 1).map_or(text.len(), |x| x.start));
        if from >= to { return None }
        let line = text[..from].matches('\n').count() + 1;
        let mut out = String::with_capacity(to - from);
        while let Some((a, z, new)) = cuts.next_if(|c| c.0 < to) { if a < from { continue } out.push_str(&text[from..a]); out.push_str(&new); from = z; }
        out.push_str(&text[from..to]);
        Some(json!({ "line": line, "slug": s.slug, "text": out }))
    }).collect()
}

/// The text as HTML of our own: tags that stand in a page are shown as letters, so a page can run nothing.
fn draw(b: &Base, i: usize) -> String {
    let p = &b.pages[i];
    let mut meta = false;
    let mut heads = p.sections.iter().skip(1);
    let events = Parser::new_ext(p.text(), base::options()).filter_map(|e| Some(match e {
        Event::Start(Tag::MetadataBlock(_)) => { meta = true; return None }
        Event::End(TagEnd::MetadataBlock(_)) => { meta = false; return None }
        _ if meta => return None,
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        Event::Start(Tag::Heading { level, classes, attrs, .. }) => Event::Start(Tag::Heading { level, id: heads.next().map(|s| CowStr::from(s.slug.clone())), classes, attrs }),
        Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
            let to = if matches!(link_type, LinkType::Autolink | LinkType::Email) { dest_url.to_string() } else { lead(b, i, &dest_url, matches!(link_type, LinkType::WikiLink { .. })) };
            Event::Start(Tag::Link { link_type: if matches!(link_type, LinkType::Email) { link_type } else { LinkType::Inline }, dest_url: safe(to).into(), title, id })
        }
        Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
            let to = lead(b, i, &dest_url, matches!(link_type, LinkType::WikiLink { .. }));
            // A picture of the base comes through the program, one of the net is not asked for by itself.
            let to = match to.strip_prefix("file:") { Some(f) => format!("/file?path={}", percent_encoding::utf8_percent_encode(&percent_encoding::percent_decode_str(f).decode_utf8_lossy(), percent_encoding::NON_ALPHANUMERIC)), None => "/file?path=".into() };
            Event::Start(Tag::Image { link_type: LinkType::Inline, dest_url: to.into(), title, id })
        }
        e => e,
    }));
    let mut out = String::with_capacity(p.text().len() * 3 / 2);
    pulldown_cmark::html::push_html(&mut out, events);
    out
}
fn safe(to: String) -> String {
    let low = to.trim().to_lowercase();
    if ["http://", "https://", "mailto:", "page:", "file:", "none:", "#", "obsidian://"].iter().any(|p| low.starts_with(p)) { to } else { "none:".into() }
}

fn found(b: &Base, words: &str, limit: usize, aside: bool) -> Value {
    let r = search::search(b, &search::Ask { words, limit, aside, folder: None });
    json!({ "words": words, "files": search::documents(b, words, aside).into_iter().take(20).map(|i| b.docs[i].path.as_str()).collect::<Vec<_>>(), "total": r.total, "hits": r.hits.iter().map(|h| { let p = &b.pages[h.page]; json!({ "path": p.path, "title": p.title, "group": p.group, "aside": p.aside, "heading": h.heading, "line": h.line, "parts": h.parts }) }).collect::<Vec<_>>() })
}

/// A file of the base for the browser: the bytes, what they are, and whether the browser shows them itself. Only from this folder, and nothing hidden in it.
pub fn file(known: &Known, path: &str) -> Option<(Vec<u8>, &'static str, bool)> {
    let root = fs::canonicalize(&known.path).ok()?;
    let file = fs::canonicalize(root.join(path)).ok()?;
    let inside = file.strip_prefix(&root).ok()?;
    if !file.is_file() || inside.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) { return None }
    let (kind, shown) = match file.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase().as_str() {
        "png" => ("image/png", true), "jpg" | "jpeg" => ("image/jpeg", true), "gif" => ("image/gif", true), "webp" => ("image/webp", true), "avif" => ("image/avif", true), "svg" => ("image/svg+xml", true),
        "pdf" => ("application/pdf", true), "txt" | "csv" | "tsv" | "json" | "log" | "yaml" | "yml" | "xml" => ("text/plain; charset=utf-8", true),
        _ => ("application/octet-stream", false),
    };
    Some((fs::read(file).ok()?, kind, shown))
}
