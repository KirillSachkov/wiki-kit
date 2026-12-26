//! The Knowledge tab in Herdr: a mod that comes with this program and stands in the right panel of herdr-kit.
//! The mod is copied to Herdr, the tab is written into the layout, its keys into keys.json: "Tabs of other mods" in docs/architecture.md of herdr-kit.
use crate::{lang, system};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub const MOD: &str = "wiki-kit";
macro_rules! ours { ($($f:literal),*) => { [$(($f, include_str!(concat!("../herdr/wiki-kit/", $f)))),*] }; }
const FILES: [(&str, &str); 16] = ours!["mod.json", "main.js", "panel.js", "graph.js", "reader.js", "map.js", "parts.js", "store.js", "model.js", "words.js", "book.svg", "graph.svg", "comet.svg", "open.svg", "globe.svg", "expand.svg"];

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum State { /// There is no herdr-kit on this computer.
    None, Off, /// The tab is of another version.
    Old, On }

fn app() -> PathBuf { std::env::var_os("HERDR_APP_HOME").map_or_else(|| system::home().join(".config/herdr-app"), PathBuf::from) }
fn mod_at() -> PathBuf { app().join("mods").join(MOD) }
fn layout_at() -> PathBuf { app().join("layouts/kit.json") }
fn keys_at() -> PathBuf { app().join("keys.json") }
fn json_of(p: &Path) -> Result<Option<Value>> {
    match fs::read_to_string(p) { Ok(s) => Ok(Some(serde_json::from_str(&s).with_context(|| p.display().to_string())?)), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None), Err(e) => Err(e).with_context(|| p.display().to_string()) }
}
fn write_json(p: &Path, v: &Value) -> Result<()> { system::write(p, format!("{}\n", serde_json::to_string_pretty(v)?).as_bytes()) }
fn find<'a>(n: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    if n["id"] == id { return Some(n) }
    n.get_mut("children")?.as_array_mut()?.iter_mut().find_map(|c| find(c, id))
}

/// The path that outlives an update: of the installed program, not of the folder it was built in.
fn program() -> PathBuf {
    let own = std::env::current_exe().unwrap_or_else(|_| "wiki-kit".into());
    let put = crate::life::place();
    if put.is_file() { put } else { own }
}
fn shipped() -> BTreeMap<String, String> {
    let mut all: BTreeMap<String, String> = FILES.iter().map(|(n, b)| ((*n).to_owned(), (*b).to_owned())).collect();
    all.insert("place.js".into(), format!("// Written by wiki-kit when it puts the tab into Herdr.\nexport default {};\n", json!({ "program": program(), "lang": lang::code() })));
    all
}
fn keys() -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    let mac = cfg!(target_os = "macos");
    let own = |k: &str| format!("{MOD}.{k}");
    vec![
        ("layout:kit", vec![(if mac { "cmd-shift-k" } else { "alt-shift-k" }, format!("kit.tab-{MOD}"))]),
        ("mod:wiki-kit", if mac { vec![("cmd-w", own("close")), ("cmd-f", own("find"))] } else { vec![("ctrl-w", own("close")), ("ctrl-shift-w", own("close")), ("ctrl-f", own("find"))] }),
    ]
}

pub fn state() -> Result<State> {
    let Some(mut layout) = json_of(&layout_at())? else { return Ok(State::None) };
    if find(&mut layout, "panel-body").is_none() { return Ok(State::None) }
    if find(&mut layout, MOD).is_none() || !mod_at().is_dir() { return Ok(State::Off) }
    Ok(if shipped().iter().all(|(n, b)| fs::read_to_string(mod_at().join(n)).is_ok_and(|have| &have == b)) { State::On } else { State::Old })
}

pub fn put() -> Result<()> {
    // Herdr loads a mod anew after each change, so only what differs is written; the tab comes last, when there is something in it.
    let now = shipped();
    for (n, b) in &now { let at = mod_at().join(n); if fs::read_to_string(&at).ok().as_ref() != Some(b) { system::write(&at, b.as_bytes())?; } }
    for e in fs::read_dir(mod_at())?.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        // Herdr puts its own types beside a mod.
        if !now.contains_key(&n) && !n.ends_with(".d.ts") && n != "jsconfig.json" && e.path().is_file() { fs::remove_file(e.path())?; }
    }
    let mut layout = json_of(&layout_at())?.context("kit.json")?;
    // The keys come with the tab once: who has taken one away does not get it back with an update.
    if find(&mut layout, MOD).is_some() { return Ok(()) }
    let tab = json!({ "id": MOD, "type": "block", "content": { "mod": MOD, "props": { "tab": { "title": { "en": "Knowledge", "ru": "Знания" }, "icon": format!("mods/{MOD}/book.svg"), "width": 420 } } } });
    find(&mut layout, "panel-body").and_then(|b| b["children"].as_array_mut()).context("panel-body")?.push(tab);
    write_json(&layout_at(), &layout)?;
    let mut have = json_of(&keys_at())?.unwrap_or_else(|| json!({}));
    let before = have.clone();
    for (section, list) in keys() { for (key, action) in list {
        // A key a person uses for something else stays theirs.
        if have[section].get(key).is_none() && (section != "layout:kit" || have["global"].get(key).is_none()) {
            if !have[section].is_object() { have[section] = json!({}); }
            have[section][key] = action.into();
        }
    } }
    if have != before { write_json(&keys_at(), &have)?; }
    Ok(())
}

pub fn take() -> Result<()> {
    if let Some(mut layout) = json_of(&layout_at())? && find(&mut layout, MOD).is_some() && let Some(panel) = find(&mut layout, "panel-body") {
        if let Some(kids) = panel["children"].as_array_mut() { kids.retain(|c| c["id"] != MOD); }
        if panel["active"] == MOD { panel.as_object_mut().map(|p| p.shift_remove("active")); }
        write_json(&layout_at(), &layout)?;
    }
    if let Some(mut have) = json_of(&keys_at())? {
        let before = have.clone();
        for (section, list) in keys() {
            let Some(s) = have.get_mut(section).and_then(Value::as_object_mut) else { continue };
            for (key, action) in list { if s.get(key).and_then(Value::as_str) == Some(action.as_str()) { s.shift_remove(key); } }
            if section != "layout:kit" && s.is_empty() { have.as_object_mut().map(|o| o.shift_remove(section)); }
        }
        if have != before { write_json(&keys_at(), &have)?; }
    }
    if mod_at().is_dir() { fs::remove_dir_all(mod_at())?; }
    Ok(())
}
/// After an update of the program the tab gets the version that goes with it.
pub fn refresh() -> Result<bool> { if state()? == State::Old { put()?; return Ok(true) } Ok(false) }
