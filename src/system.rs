//! What the program asks of the computer: folders of its own, files written whole, other programs.
use anyhow::{Context, Result};
use std::{fs, path::{Path, PathBuf}, process::{Command, Stdio}};

fn var(name: &str) -> Option<PathBuf> { std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from) }
pub fn home() -> PathBuf { var("HOME").or_else(|| var("USERPROFILE")).unwrap_or_else(|| ".".into()) }
/// The list of bases. Deleting it takes no page away.
pub fn config_dir() -> PathBuf {
    var("WIKI_KIT_CONFIG_DIR").unwrap_or_else(|| {
        if cfg!(windows) && let Some(d) = var("APPDATA") { return d.join("wiki-kit") }
        var("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config")).join("wiki-kit")
    })
}
/// Places of the graph, pages that were read and the running page: may be deleted at any time.
pub fn cache_dir() -> PathBuf {
    var("WIKI_KIT_CACHE_DIR").unwrap_or_else(|| {
        if cfg!(windows) && let Some(d) = var("LOCALAPPDATA") { return d.join("wiki-kit") }
        var("XDG_CACHE_HOME").unwrap_or_else(|| home().join(".cache")).join("wiki-kit")
    })
}

/// A file is replaced whole or not at all. A link stays a link: what it leads to is written.
pub fn write(path: &Path, body: &[u8]) -> Result<()> { put(path, body, false) }
/// The same for the cache: it holds what the pages say, so nobody else on this computer may read it.
pub fn write_own(path: &Path, body: &[u8]) -> Result<()> { put(path, body, true) }
fn put(path: &Path, body: &[u8], own: bool) -> Result<()> {
    let path = &fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = path.parent().context("no folder")?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let new = dir.join(format!(".{name}.{}.new", std::process::id()));
    let mut o = fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)] if own { std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600); }
    o.open(&new).and_then(|mut f| std::io::Write::write_all(&mut f, body)).inspect_err(|_| { let _ = fs::remove_file(&new); }).with_context(|| new.display().to_string())?;
    if !own && let Ok(old) = fs::metadata(path) { let _ = fs::set_permissions(&new, old.permissions()); }
    fs::rename(&new, path).inspect_err(|_| { let _ = fs::remove_file(&new); }).with_context(|| path.display().to_string())
}

/// `~/notes`, `./notes` and `notes` as a whole path. Windows' own `\\?\` in front is taken away: other programs do not read it.
pub fn whole(path: &str) -> Result<PathBuf> {
    let p = match path.strip_prefix("~") {
        Some("") => home(),
        Some(rest) if rest.starts_with(['/', '\\']) => home().join(&rest[1..]),
        _ => PathBuf::from(path),
    };
    let p = fs::canonicalize(&p).with_context(|| p.display().to_string())?;
    Ok(match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) { Some(s) if !s.starts_with("UNC") => s.into(), _ => p })
}
/// The home folder as `~`.
pub fn short(path: &Path) -> String {
    match path.strip_prefix(home()) { Ok(p) if !p.as_os_str().is_empty() => format!("~/{}", slashes(p)), _ => path.display().to_string() }
}
pub fn slashes(path: &Path) -> String {
    let s = path.to_string_lossy();
    if cfg!(windows) { s.replace('\\', "/") } else { s.into_owned() }
}

pub fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
/// Opens an address or a folder with the program of the system.
pub fn open(what: &str) -> bool {
    let (program, args): (&str, Vec<&str>) = if cfg!(target_os = "macos") { ("open", vec![what]) }
        else if cfg!(windows) { ("rundll32", vec!["url.dll,FileProtocolHandler", what]) }
        else { ("xdg-open", vec![what]) };
    Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}
/// A program that goes on after this one has ended.
pub fn detached(program: &Path, args: &[&str]) -> Result<()> {
    let mut c = Command::new(program);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)] { use std::os::unix::process::CommandExt; c.process_group(0); }
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0000_0208); keep_output(); }
    c.spawn()?;
    Ok(())
}

/// Windows gives a new program every handle that may be inherited. With our output in its hands, whoever waits for the end of that output would wait for it too.
#[cfg(windows)]
fn keep_output() {
    use std::os::windows::io::{AsRawHandle, RawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" { fn SetHandleInformation(handle: RawHandle, mask: u32, flags: u32) -> i32; }
    for h in [std::io::stdin().as_raw_handle(), std::io::stdout().as_raw_handle(), std::io::stderr().as_raw_handle()] {
        // SAFETY: the three handles belong to this process, and only the flag of inheriting changes.
        if !h.is_null() { unsafe { SetHandleInformation(h, 1, 0); } }
    }
}
