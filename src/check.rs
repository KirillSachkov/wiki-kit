//! What is wrong with a base, and its table of contents.
use crate::{base::{Base, Page, To, within}, system};
use anyhow::{Context, Result};
use std::{fmt::Write, fs, time::{SystemTime, UNIX_EPOCH}};

pub struct Broken { pub page: usize, pub line: usize, pub link: String, /// The page is there, its heading is not.
    pub heading: bool }
pub struct Check {
    pub broken: Vec<Broken>,
    /// Nobody links to them and they link to nobody.
    pub alone: Vec<usize>,
    /// (page, days since the date it names)
    pub old: Vec<(usize, i64)>,
    /// Documents no page tells about: nobody finds them by what they say.
    pub loose: Vec<usize>,
    pub index: Option<String>,
    /// Days since the person went through the base, when it is time to do it again.
    pub review: Option<i64>,
}
impl Check { pub fn bad(&self) -> bool { !self.broken.is_empty() || self.index.is_some() } }

pub fn check(base: &Base) -> Result<Check> {
    let edges = base.edges();
    let mut linked = vec![false; base.pages.len()];
    for (a, b) in &edges { linked[*a] = true; linked[*b] = true; }
    let broken = base.pages.iter().enumerate().flat_map(|(i, p)| p.links.iter().filter(|l| matches!(l.to, To::Nothing | To::NoHeading(_))).map(move |l| Broken { page: i, line: l.line, link: l.raw.clone(), heading: matches!(l.to, To::NoHeading(_)) })).collect();
    let now = today();
    let old = base.pages.iter().enumerate().filter(|(_, p)| !p.aside).filter_map(|(i, p)| {
        // The longest place that fits is the closest rule.
        let days = base.settings.fresh.iter().filter(|(place, _)| within(&p.path, place)).max_by_key(|(place, _)| place.len())?.1;
        let age = now - dates(&p.lead).into_iter().max()?;
        (age > *days).then_some((i, age))
    }).collect();
    let index = match &base.settings.index { Some(x) if fs::read_to_string(base.root.join(&x.file)).unwrap_or_default() != contents(base)? => Some(x.file.clone()), _ => None };
    let review = base.settings.reviewed.as_deref().and_then(|d| dates(d).pop()).map(|d| now - d).filter(|age| *age > base.settings.review.unwrap_or(30));
    Ok(Check { broken, alone: (0..base.pages.len()).filter(|i| !linked[*i]).collect(), loose: base.docs.iter().enumerate().filter(|(_, d)| !d.aside && !d.near && d.pages.is_empty()).map(|(i, _)| i).collect(), old, index, review })
}

/// Days since 1970-01-01.
pub fn today() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64 / 86400) }
fn day(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1970..3000).contains(&y) { return None }
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y / 400, y % 400);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}
/// 2026-12-25 and 25.12.2026.
pub fn dates(text: &str) -> Vec<i64> {
    text.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').filter_map(|w| {
        let w = w.trim_matches(['.', '-']);
        let n: Vec<i64> = w.split(['.', '-']).map(str::parse).collect::<Result<_, _>>().ok()?;
        match n[..] { [a, b, c] if w.contains('-') && a > 31 => day(a, b, c), [a, b, c] if w.contains('.') => day(c, b, a), _ => None }
    }).collect()
}

// --- The table of contents

fn escaped(s: &str) -> String { s.replace('[', "［").replace(']', "］").replace('<', "‹").replace('>', "›") }
fn address(path: &str) -> String { path.split('/').map(|p| percent_encoding::utf8_percent_encode(p, percent_encoding::NON_ALPHANUMERIC).to_string().replace("%2D", "-").replace("%2E", ".").replace("%5F", "_")).collect::<Vec<_>>().join("/") }
fn about(base: &Base, p: &Page) -> String {
    let text = p.summary.as_ref().or(base.settings.about.get(&p.path)).unwrap_or(&p.lead);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= 200 { return text }
    let cut: String = text.chars().take(200).collect();
    // A whole sentence reads better than a cut one.
    match cut.rfind(". ") { Some(i) if i > 60 => cut[..=i].to_owned(), _ => format!("{}…", cut.rsplit_once(' ').map_or(cut.as_str(), |(a, _)| a)) }
}
/// Pages by folders. An archive has a table of its own, if it needs one.
pub fn contents(base: &Base) -> Result<String> {
    let index = base.settings.index.as_ref().context("wiki.json: index")?;
    let mut out = match &index.intro {
        Some(f) => format!("{}\n", fs::read_to_string(base.root.join(f)).with_context(|| f.clone())?.trim_end()),
        None => format!("# {}\n", base.title()),
    };
    let dir = index.file.rsplit_once('/').map_or("", |(d, _)| d);
    let up = "../".repeat(if dir.is_empty() { 0 } else { dir.split('/').count() });
    let mut last = None;
    let mut pages: Vec<&Page> = base.pages.iter().filter(|p| !p.aside && p.path != index.file).collect();
    pages.sort_by_key(|p| p.path.rsplit_once('/').unwrap_or(("", &p.path)));
    for p in pages {
        let folder = p.path.rsplit_once('/').map_or("", |(d, _)| d);
        if last != Some(folder) { let _ = write!(out, "\n## {}\n\n", if folder.is_empty() { "/" } else { folder }); last = Some(folder); }
        let words = about(base, p);
        let _ = writeln!(out, "- [{}]({up}{}){}", escaped(&p.title), address(&p.path), if words.is_empty() { String::new() } else { format!(" · {words}") });
    }
    Ok(out)
}
/// Writes the table anew. Tells whether it has changed.
pub fn write_index(base: &Base) -> Result<bool> {
    let index = base.settings.index.as_ref().context("wiki.json: index")?;
    let at = base.root.join(&index.file);
    let text = contents(base)?;
    if fs::read_to_string(&at).is_ok_and(|old| old == text) { return Ok(false) }
    system::write(&at, text.as_bytes())?;
    Ok(true)
}
