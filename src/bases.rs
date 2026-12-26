//! Which bases this computer knows, and which of them is meant.
use crate::{system::{self, short, whole}};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Known { pub name: String, pub path: PathBuf }
#[derive(Serialize, Deserialize, Default)]
pub struct Bases {
    #[serde(default)] pub bases: Vec<Known>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub current: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub lang: Option<String>,
    /// The text of the skill this program has put for the agents: an edited one is somebody's work.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub skill: Option<String>,
}

fn file() -> PathBuf { system::config_dir().join("config.json") }

impl Bases {
    pub fn read() -> Result<Bases> {
        match fs::read_to_string(file()) {
            Ok(s) => serde_json::from_str(&s).with_context(|| file().display().to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Bases::default()),
            Err(e) => Err(e).with_context(|| file().display().to_string()),
        }
    }
    pub fn save(&self) -> Result<()> { system::write(&file(), format!("{}\n", serde_json::to_string_pretty(self)?).as_bytes()) }

    pub fn current(&self) -> Option<&Known> {
        self.current.as_ref().and_then(|n| self.bases.iter().find(|b| &b.name == n)).or(self.bases.first())
    }
    /// The base by its name or folder; without a word, WIKI_KIT_BASE and then the current one.
    pub fn find(&self, word: Option<&str>) -> Result<Known> {
        let word = word.map(str::to_owned).or_else(|| std::env::var("WIKI_KIT_BASE").ok().filter(|v| !v.is_empty()));
        let Some(word) = word else {
            return self.current().cloned().with_context(|| l!("No knowledge base is connected yet: wiki-kit add <folder>", "База знаний ещё не подключена: wiki-kit add <папка>"));
        };
        if let Some(b) = self.bases.iter().find(|b| b.name == word) { return Ok(b.clone()) }
        match whole(&word) {
            Ok(path) if path.is_dir() => Ok(self.bases.iter().find(|b| b.path == path).cloned().unwrap_or_else(|| Known { name: name_of(&path), path })),
            _ => { let names = self.names(); bail!(l!("There is no base “{word}”. Known: {names}", "Базы «{word}» нет. Известны: {names}")) }
        }
    }
    fn names(&self) -> String { if self.bases.is_empty() { "–".into() } else { self.bases.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ") } }

    pub fn add(&mut self, folder: &str, name: Option<&str>) -> Result<Known> {
        let path = whole(folder)?;
        if !path.is_dir() { let at = short(&path); bail!(l!("Not a folder: {at}", "Это не папка: {at}")) }
        if let Some(b) = self.bases.iter().find(|b| b.path == path).cloned() {
            if name.is_none_or(|n| n == b.name) { self.current = Some(b.name.clone()); return Ok(b) }
            self.bases.retain(|x| x.path != path);
        }
        let want = name.map(str::to_owned).unwrap_or_else(|| name_of(&path));
        if name.is_some() && self.bases.iter().any(|b| b.name == want) { bail!(l!("The name “{want}” is taken", "Имя «{want}» занято")) }
        let mut free = want.clone();
        for n in 2.. { if self.bases.iter().all(|b| b.name != free) { break } free = format!("{want}-{n}"); }
        let b = Known { name: free, path };
        self.bases.push(b.clone());
        self.current = Some(b.name.clone());
        Ok(b)
    }
    pub fn choose(&mut self, name: &str) -> Result<Known> {
        let b = self.known(name)?;
        self.current = Some(b.name.clone());
        Ok(b)
    }
    /// Forgets the base. Its files stay.
    pub fn drop(&mut self, name: &str) -> Result<Known> {
        let b = self.known(name)?;
        self.bases.retain(|x| x.name != b.name);
        if self.current.as_ref() == Some(&b.name) { self.current = self.bases.first().map(|b| b.name.clone()); }
        Ok(b)
    }
    fn known(&self, name: &str) -> Result<Known> {
        self.bases.iter().find(|b| b.name == name).cloned().with_context(|| { let names = self.names(); l!("There is no base “{name}”. Known: {names}", "Базы «{name}» нет. Известны: {names}") })
    }
}

/// A folder called `wiki` or `docs` says little: the one it lies in is named too.
fn name_of(path: &Path) -> String {
    let part = |p: Option<&Path>| p.and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
    let own = part(Some(path)).unwrap_or_else(|| "base".into());
    match part(path.parent()) { Some(up) if ["wiki", "docs", "notes", "vault"].contains(&own.to_lowercase().as_str()) => format!("{up}-{own}"), _ => own }
}
