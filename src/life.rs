//! The life of the program on a computer: where it stands, its skill, its update and its end.
use crate::{bases::Bases, system};
use anyhow::{Context, Result, bail};
use std::{fs, path::PathBuf, process::Command};

const SKILL: [(&str, &str); 3] = [("SKILL.md", include_str!("../skill/llm-wiki/SKILL.md")), ("setup.md", include_str!("../skill/llm-wiki/setup.md")), ("documents.md", include_str!("../skill/llm-wiki/documents.md"))];
/// The files of the skill in 0.4: an update takes the last one away.
const BEFORE: [&str; 4] = ["SKILL.md", "setup.md", "documents.md", "files.md"];
pub const NAME: &str = "llm-wiki";

pub fn place() -> PathBuf {
    if let Some(d) = std::env::var_os("WIKI_KIT_BIN") { return PathBuf::from(d).join(exe()) }
    if cfg!(windows) && let Some(d) = std::env::var_os("LOCALAPPDATA") { return PathBuf::from(d).join("Programs/wiki-kit").join(exe()) }
    system::home().join(".local/bin").join(exe())
}
fn exe() -> &'static str { if cfg!(windows) { "wiki-kit.exe" } else { "wiki-kit" } }

/// Puts this very program where it lives, then brings what it has given to others up to date.
pub fn setup() -> Result<()> {
    let own = std::env::current_exe()?;
    let to = place();
    if fs::canonicalize(&own).ok() != fs::canonicalize(&to).ok() || !to.exists() {
        let dir = to.parent().context("folder")?;
        fs::create_dir_all(dir)?;
        let new = dir.join(format!(".wiki-kit.{}.new", std::process::id()));
        fs::copy(&own, &new)?;
        // Windows does not replace a program that runs, but lets it be renamed.
        if cfg!(windows) && to.exists() { let old = to.with_extension("old"); let _ = fs::remove_file(&old); fs::rename(&to, &old)?; }
        fs::rename(&new, &to).inspect_err(|_| { let _ = fs::remove_file(&new); })?;
    }
    crate::web::stop();
    let at = system::short(&to);
    let version = env!("CARGO_PKG_VERSION");
    println!("{}", l!("wiki-kit {version} is in {at}", "wiki-kit {version} стоит в {at}"));
    // Started from its place, the tab names the program that stays.
    let out = Command::new(&to).arg("refresh").status()?;
    if !out.success() { bail!("wiki-kit refresh") }
    let on_path = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| Some(d.as_path()) == to.parent()));
    if !on_path { let dir = system::short(to.parent().unwrap_or(&to)); println!("{}", l!("Add {dir} to PATH to call it by name", "Добавь {dir} в PATH, чтобы звать её по имени")); }
    if Bases::read()?.bases.is_empty() { println!("{}", l!("Next: wiki-kit add <folder>, or wiki-kit new <folder> for an empty one", "Дальше: wiki-kit add <папка> или wiki-kit new <папка>, если базы ещё нет")); }
    Ok(())
}
pub fn refresh() -> Result<()> {
    if crate::herdr::refresh()? { println!("{}", l!("The Knowledge tab in Herdr is updated", "Вкладка «Знания» в Herdr обновлена")); }
    if skill_state()? == Skill::Old { skill_put()?; println!("{}", l!("The skill {NAME} is updated", "Скилл {NAME} обновлён")); }
    Ok(())
}

// --- The skill

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Skill { Off, Old, On, /// This very text, put by another program: that one keeps it.
    Same, /// Somebody else's text, or ours edited: it is not touched.
    Theirs }
fn folders() -> [PathBuf; 2] { [system::home().join(".agents/skills"), system::home().join(".claude/skills")] }
/// FNV-1a: written to a file, so it must stay the same in every version of Rust. Git on Windows may have changed the line ends.
fn sum(texts: impl Iterator<Item = String>) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for t in texts { for b in t.replace("\r\n", "\n").bytes().chain([0]) { h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3); } }
    format!("{h:016x}")
}
fn lies(dir: &std::path::Path) -> Option<String> {
    let at = dir.join(NAME);
    if fs::symlink_metadata(&at).is_err() { return None }
    // A file an earlier version did not have adds nothing, so its skill is still known as ours.
    let of = |names: &[&str]| sum(names.iter().filter_map(|n| fs::read_to_string(at.join(n)).ok()));
    let old = of(&BEFORE);
    if at.join(BEFORE[3]).is_file() && Bases::read().is_ok_and(|b| b.skill.as_ref() == Some(&old)) { return Some(old) }
    Some(of(&SKILL.map(|s| s.0)))
}
pub fn skill_state() -> Result<Skill> {
    let now = sum(SKILL.iter().map(|(_, b)| (*b).to_owned()));
    let mine = Bases::read()?.skill;
    let have: Vec<Option<String>> = folders().iter().map(|d| lies(d)).collect();
    Ok(if have.iter().all(Option::is_none) { Skill::Off }
        else if mine.is_none() && have.iter().all(|h| h.as_ref() == Some(&now)) { Skill::Same }
        else if have.iter().flatten().any(|h| Some(h) != mine.as_ref()) { Skill::Theirs }
        else if have.iter().any(|h| h.as_ref() != Some(&now)) { Skill::Old } else { Skill::On })
}
pub fn skill_put() -> Result<()> {
    if skill_state()? == Skill::Old { for d in folders() { let _ = fs::remove_file(d.join(NAME).join(BEFORE[3])); } }
    for d in folders() { for (n, b) in SKILL { system::write(&d.join(NAME).join(n), b.as_bytes())?; } }
    let mut b = Bases::read()?;
    b.skill = Some(sum(SKILL.iter().map(|(_, b)| (*b).to_owned())));
    b.save()
}
pub fn skill_take() -> Result<()> {
    if !matches!(skill_state()?, Skill::On | Skill::Old) { return Ok(()) }
    for d in folders() { let at = d.join(NAME); if at.is_dir() { fs::remove_dir_all(at)?; } }
    let mut b = Bases::read()?;
    b.skill = None;
    b.save()
}

// --- Update and end

pub fn upgrade() -> Result<()> {
    let from = "https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main";
    let ok = if cfg!(windows) { Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &format!("irm {from}/install.ps1 | iex")]).status() }
        else { Command::new("sh").args(["-c", &format!("curl -fsSL {from}/install.sh | sh")]).status() }?;
    if !ok.success() { bail!(l!("The update did not go through, the old version stays", "Обновление не прошло, прежняя версия на месте")) }
    Ok(())
}
/// The pages of the bases are the person's: they are not touched.
pub fn uninstall() -> Result<()> {
    crate::web::stop();
    crate::herdr::take()?;
    skill_take()?;
    // Only files of our own: both folders may be named by the person.
    let ours = |n: &str| n == "config.json" || n == "server.json" || n.starts_with("graph-") && n.ends_with(".json") || (n.starts_with("pages-") || n.starts_with("texts-")) && n.ends_with(".bin");
    for d in [system::config_dir(), system::cache_dir()] {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() { if ours(&e.file_name().to_string_lossy()) { fs::remove_file(e.path())?; } }
        let _ = fs::remove_dir(&d);
    }
    let at = place();
    if at.is_file() { if cfg!(windows) { let _ = fs::rename(&at, at.with_extension("old")); } else { fs::remove_file(at)?; } }
    Ok(())
}
