//! wiki-kit: a knowledge base of plain Markdown files. This file reads the command and prints.
#[macro_use] mod lang;
mod ask;
mod base;
mod bases;
mod check;
mod graph;
mod herdr;
mod life;
mod search;
mod system;
mod web;

use anyhow::{Context, Result, bail};
use base::{Base, To};
use bases::Bases;
use serde_json::{Value, json};
use std::{fs, io::{IsTerminal, Write}, path::Path, process::ExitCode};

fn main() -> ExitCode {
    lang::set(Bases::read().ok().and_then(|b| b.lang).as_deref());
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(e) => { eprintln!("{e:#}"); ExitCode::from(2) }
    }
}
/// A reader like `head` may leave before the end.
fn say(s: impl AsRef<str>) { let _ = writeln!(std::io::stdout(), "{}", s.as_ref()); }
fn say_json(v: &Value) { say(serde_json::to_string_pretty(v).unwrap_or_default()) }

struct Line { words: Vec<String>, json: bool, all: bool, base: Option<String>, name: Option<String>, folder: Option<String>, limit: usize, port: Option<u16>, print: bool }
fn line(args: Vec<String>) -> Result<Line> {
    let mut l = Line { words: vec![], json: false, all: false, base: None, name: None, folder: None, limit: 8, port: None, print: false };
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().with_context(|| l!("{a} needs a value", "У {a} должно быть значение"));
        match a.as_str() {
            "--json" => l.json = true,
            "--all" => l.all = true,
            "--print" => l.print = true,
            "--base" => l.base = Some(next()?),
            "--name" => l.name = Some(next()?),
            "--in" => l.folder = Some(next()?),
            "--limit" => l.limit = next()?.parse().ok().filter(|n| *n > 0).context("--limit")?,
            "--port" => l.port = Some(next()?.parse().context("--port")?),
            "--help" | "-h" => l.words.insert(0, "help".into()),
            "--version" | "-V" => l.words.insert(0, "version".into()),
            s if s.starts_with("--") => bail!(l!("Unknown option {s}. See wiki-kit help", "Нет такого параметра: {s}. Смотри wiki-kit help")),
            _ => l.words.push(a),
        }
    }
    Ok(l)
}

fn run(args: Vec<String>) -> Result<ExitCode> {
    // What a window asks may hold any words.
    if args.first().is_some_and(|a| a == "ask") {
        let q: Value = serde_json::from_str(args.get(1).context("ask '<json>'")?)?;
        say(ask::answer(&Default::default(), &q).unwrap_or_else(|e| json!({ "error": format!("{e:#}") })).to_string());
        return Ok(ExitCode::SUCCESS)
    }
    let o = line(args)?;
    let rest = &o.words[o.words.len().min(1)..];
    let first = || rest.first().map(String::as_str);
    let need = |what: String| first().with_context(|| l!("Name {what}", "Укажи {what}"));
    let open = || -> Result<Base> { Base::read(&Bases::read()?.find(o.base.as_deref())?) };
    match o.words.first().map_or("list", String::as_str) {
        "help" => say(help()),
        "version" => say(format!("wiki-kit {}", env!("CARGO_PKG_VERSION"))),
        "add" => {
            let mut b = Bases::read()?;
            let k = b.add(need(l!("a folder", "папку"))?, o.name.as_deref())?;
            b.save()?;
            let base = Base::read(&k)?;
            let (name, pages, links) = (&k.name, base.pages.len(), base.edges().len());
            say(l!("The base “{name}” is connected: {pages} pages, {links} links", "База «{name}» подключена: страниц {pages}, связей {links}"));
        }
        "new" => new(need(l!("a folder", "папку"))?, o.name.as_deref())?,
        "use" | "drop" => {
            let mut b = Bases::read()?;
            let word = need(l!("a base", "базу"))?;
            let k = if o.words[0] == "use" { b.choose(word)? } else { b.drop(word)? };
            b.save()?;
            let (name, at) = (&k.name, system::short(&k.path));
            say(if o.words[0] == "use" { l!("The current base is “{name}”", "Текущая база – «{name}»") } else { l!("The base “{name}” is forgotten, its files stay in {at}", "База «{name}» убрана из списка, файлы остались в {at}") });
        }
        "list" | "status" => {
            let b = Bases::read()?;
            let now = b.current().map(|k| k.name.clone());
            if o.json { say_json(&json!(b.bases.iter().map(|k| json!({ "name": k.name, "path": k.path, "current": Some(&k.name) == now.as_ref() })).collect::<Vec<_>>())); return Ok(ExitCode::SUCCESS) }
            if b.bases.is_empty() { say(l!("No knowledge base is connected yet.\n  wiki-kit add <folder>   a folder with Markdown files, from Obsidian too\n  wiki-kit new <folder>   an empty one to start with\n  wiki-kit help           everything else", "База знаний ещё не подключена.\n  wiki-kit add <папка>   папка с файлами Markdown, из Obsidian тоже\n  wiki-kit new <папка>   пустая база для начала\n  wiki-kit help          все команды")); }
            for k in &b.bases { say(format!("{} {}  {}{}", if Some(&k.name) == now.as_ref() { "*" } else { " " }, k.name, system::short(&k.path), if k.path.is_dir() { String::new() } else { l!("  – the folder is gone", "  – папки нет") })); }
        }
        "where" => say(Bases::read()?.find(o.base.as_deref())?.path.display().to_string()),
        "rules" => { let b = open()?; if let Some(p) = rules(&b) { say(p.display().to_string()) } }
        "search" => find(&open()?, &o, &rest.join(" "))?,
        "links" => links(&open()?, need(l!("a page", "страницу"))?, o.json)?,
        "files" => files(&open()?, &rest.join(" "), &o)?,
        "check" => return look_over(&open()?, o.json),
        "index" => {
            let b = open()?;
            if b.settings.index.is_none() { bail!(l!("This base has no table of contents: add \"index\": {{ \"file\": \"index.md\" }} to its wiki.json", "У этой базы нет оглавления: добавь \"index\": {{ \"file\": \"index.md\" }} в её wiki.json")) }
            say(if check::write_index(&b)? { l!("The table of contents is written", "Оглавление обновлено") } else { l!("The table of contents is up to date", "Оглавление уже свежее") });
        }
        "open" => {
            let mut all = Bases::read()?;
            let known = all.find(o.base.as_deref())?;
            let page = match first() { Some(w) => { let b = Base::read(&known)?; Some(b.pages[b.page(w)?].path.clone()) } None => None };
            if o.base.is_some() { all.choose(&known.name)?; all.save()?; }
            let at = web::address(page.as_deref())?;
            if o.print || !system::open(&at) { say(at) } else { say(l!("The base is open in the browser", "База открыта в браузере")) }
        }
        "serve" => web::serve(o.port)?,
        "stop" => { web::stop(); }
        "herdr" => tab(first())?,
        "skill" => skill(first())?,
        "lang" => {
            let mut b = Bases::read()?;
            b.lang = match need(l!("en, ru or auto", "en, ru или auto"))? { "auto" => None, w @ ("en" | "ru") => Some(w.into()), w => bail!("en | ru | auto, {w}") };
            b.save()?;
            // The tab learns the language with its files, the page with a new start.
            web::stop();
            if herdr::state()? != herdr::State::None { std::process::Command::new(std::env::current_exe()?).arg("refresh").status()?; }
        }
        "setup" => life::setup()?,
        "refresh" => life::refresh()?,
        "upgrade" => life::upgrade()?,
        "uninstall" => { life::uninstall()?; say(l!("wiki-kit is removed. Your pages are where they were", "wiki-kit удалена. Страницы остались на своих местах")) }
        w => bail!(l!("There is no command “{w}”. See wiki-kit help", "Команды «{w}» нет. Смотри wiki-kit help")),
    }
    Ok(ExitCode::SUCCESS)
}

fn rules(b: &Base) -> Option<std::path::PathBuf> { b.settings.rules.as_ref().map(|r| b.root.join(r)).or_else(|| Some(b.root.join("RULES.md"))).filter(|p| p.is_file()) }

fn find(b: &Base, o: &Line, words: &str) -> Result<()> {
    if words.trim().is_empty() { bail!(l!("Name what to look for", "Укажи, что искать")) }
    let r = search::search(b, &search::Ask { words, limit: o.limit, aside: o.all, folder: o.folder.as_deref() });
    // Nothing in what is read first: the archive may know.
    let r = if r.hits.is_empty() && !o.all { let r = search::search(b, &search::Ask { words, limit: o.limit, aside: true, folder: o.folder.as_deref() }); if !r.hits.is_empty() && !o.json { say(l!("Only in what is kept aside:", "Нашлось только в отложенном:")) } r } else { r };
    if o.json {
        say_json(&json!({ "total": r.total, "hits": r.hits.iter().map(|h| { let p = &b.pages[h.page]; json!({ "path": p.path, "title": p.title, "heading": h.heading, "line": h.line, "text": h.parts.iter().map(|x| x.0.as_str()).collect::<String>(), "aside": p.aside, "score": (h.score * 100.0).round() / 100.0 }) }).collect::<Vec<_>>() }));
        return Ok(())
    }
    let bright = std::io::stdout().is_terminal();
    for h in &r.hits {
        let p = &b.pages[h.page];
        let heading = if h.heading.is_empty() || h.heading == p.title { String::new() } else { format!(" › {}", h.heading) };
        say(format!("{}:{}  {}{heading}", p.path, h.line, p.title));
        say(format!("    {}", h.parts.iter().map(|(t, on)| if *on && bright { format!("\x1b[1m{t}\x1b[0m") } else { t.clone() }).collect::<String>()));
    }
    let (total, shown) = (r.total, r.hits.len());
    say(if total == 0 { l!("Nothing found", "Ничего не нашлось") } else { l!("{total} found, {shown} shown", "нашлось: {total}, показано: {shown}") });
    Ok(())
}

fn links(b: &Base, word: &str, as_json: bool) -> Result<()> {
    let i = b.page(word)?;
    let p = &b.pages[i];
    let into: Vec<(usize, usize)> = b.pages.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(j, q)| q.links.iter().find(|l| matches!(l.to, To::Page(x) | To::NoHeading(x) if x == i)).map(|l| (j, l.line))).collect();
    let mut out: Vec<(usize, usize)> = vec![];
    for l in &p.links { if let To::Page(j) | To::NoHeading(j) = l.to && j != i && out.iter().all(|x| x.0 != j) { out.push((j, l.line)); } }
    let row = |(j, line): &(usize, usize)| json!({ "path": b.pages[*j].path, "title": b.pages[*j].title, "line": line });
    if as_json { say_json(&json!({ "path": p.path, "title": p.title, "links": out.iter().map(row).collect::<Vec<_>>(), "linked_from": into.iter().map(row).collect::<Vec<_>>() })); return Ok(()) }
    say(format!("{}  {}", p.path, p.title));
    let (a, z) = (into.len(), out.len());
    say(l!("\nLinked from: {a}", "\nСсылаются сюда: {a}"));
    for (j, n) in &into { say(format!("  {}:{n}  {}", b.pages[*j].path, b.pages[*j].title)); }
    say(l!("\nLinks to: {z}", "\nСсылается на: {z}"));
    for (j, _) in &out { say(format!("  {}  {}", b.pages[*j].path, b.pages[*j].title)); }
    let own: Vec<&base::Doc> = b.docs.iter().filter(|d| d.pages.iter().any(|x| x.0 == i)).collect();
    if !own.is_empty() { let n = own.len(); say(l!("\nFiles: {n}", "\nФайлы: {n}")); }
    for d in own { say(format!("  {}", b.root.join(&d.path).display())); }
    Ok(())
}

fn size(n: u64) -> String { if n < 1024 { l!("{n} B", "{n} Б") } else if n < 1 << 20 { let k = n.div_ceil(1024); l!("{k} KB", "{k} КБ") } else { let m = format!("{:.1}", n as f64 / 1_048_576.0); l!("{m} MB", "{m} МБ") } }
/// The documents of the base, with the page that says what is in each.
fn files(b: &Base, words: &str, o: &Line) -> Result<()> {
    let all: Vec<&base::Doc> = search::documents(b, words, o.all).into_iter().map(|i| &b.docs[i]).filter(|d| o.folder.as_deref().is_none_or(|f| base::within(&d.path, f))).collect();
    if o.json { say_json(&json!(all.iter().map(|d| json!({ "path": d.path, "file": b.root.join(&d.path), "size": d.size, "aside": d.aside, "pages": d.pages.iter().map(|(i, line, text)| json!({ "path": b.pages[*i].path, "title": b.pages[*i].title, "line": line, "text": text })).collect::<Vec<_>>() })).collect::<Vec<_>>())); return Ok(()) }
    for d in &all {
        say(format!("{}  {}", b.root.join(&d.path).display(), size(d.size)));
        say(match d.pages.first() { Some((i, line, _)) => format!("    {}:{line}  {}", b.pages[*i].path, b.pages[*i].title), None => l!("    no page tells about it", "    ни одна страница о нём не говорит") });
    }
    if all.is_empty() { say(l!("Nothing found", "Ничего не нашлось")); }
    Ok(())
}

fn look_over(b: &Base, as_json: bool) -> Result<ExitCode> {
    let c = check::check(b)?;
    let code = if c.bad() { ExitCode::from(1) } else { ExitCode::SUCCESS };
    if as_json {
        say_json(&json!({ "pages": b.pages.len(), "links": b.edges().len(), "ok": !c.bad(),
            "broken": c.broken.iter().map(|x| json!({ "page": b.pages[x.page].path, "line": x.line, "link": x.link, "missing": if x.heading { "heading" } else { "file" } })).collect::<Vec<_>>(),
            "alone": c.alone.iter().map(|i| b.pages[*i].path.as_str()).collect::<Vec<_>>(), "loose": c.loose.iter().map(|i| b.docs[*i].path.as_str()).collect::<Vec<_>>(), "old": c.old.iter().map(|(i, d)| json!({ "page": b.pages[*i].path, "days": d })).collect::<Vec<_>>(), "index_is_old": c.index, "review_days": c.review }));
        return Ok(code)
    }
    for x in &c.broken { let (p, n, link) = (&b.pages[x.page].path, x.line, &x.link); say(if x.heading { l!("{p}:{n}  no such heading: {link}", "{p}:{n}  нет такого заголовка: {link}") } else { l!("{p}:{n}  leads nowhere: {link}", "{p}:{n}  ведёт в никуда: {link}") }); }
    if let Some(f) = &c.index { say(l!("{f}  is out of date: wiki-kit index", "{f}  устарело: wiki-kit index")); }
    for (i, d) in &c.old { let p = &b.pages[*i].path; say(l!("{p}  was checked {d} days ago", "{p}  проверяли {d} дн. назад")); }
    if !c.alone.is_empty() { let n = c.alone.len(); let names = c.alone.iter().take(8).map(|i| b.pages[*i].path.as_str()).collect::<Vec<_>>().join(", "); let more = if n > 8 { ", …" } else { "" }; say(l!("Pages without links: {n} ({names}{more})", "Страницы без связей: {n} ({names}{more})")); }
    if !c.loose.is_empty() { let n = c.loose.len(); let names = c.loose.iter().take(8).map(|i| b.docs[*i].path.as_str()).collect::<Vec<_>>().join(", "); let more = if n > 8 { ", …" } else { "" }; say(l!("Files no page tells about: {n} ({names}{more})", "Файлы, о которых не говорит ни одна страница: {n} ({names}{more})")); }
    if let Some(d) = c.review { say(l!("The whole base was gone through {d} days ago: offer the person the monthly check of the skill llm-wiki", "Базу целиком проверяли {d} дн. назад: предложи человеку ежемесячную проверку из скилла llm-wiki")); }
    let (pages, links, bad) = (b.pages.len(), b.edges().len(), c.broken.len());
    say(l!("{pages} pages, {links} links, {bad} broken", "страниц: {pages}, связей: {links}, битых ссылок: {bad}"));
    Ok(code)
}

/// An empty base: a page about itself, rules, a table of contents.
fn new(folder: &str, name: Option<&str>) -> Result<()> {
    let at = match folder.strip_prefix("~/") { Some(r) => system::home().join(r), None => Path::new(folder).to_path_buf() };
    if at.exists() && fs::read_dir(&at)?.flatten().any(|e| !e.file_name().to_string_lossy().starts_with('.')) { bail!(l!("The folder is not empty. To connect it as it is: wiki-kit add {folder}", "Папка не пустая. Подключить как есть: wiki-kit add {folder}")) }
    fs::create_dir_all(&at)?;
    let files = if lang::russian() {
        [("RULES.md", include_str!("../skill/start/RULES.ru.md")), ("decisions.md", "# Решения\n\nЧто выбрано и почему. Запись правят на месте: одна тема – одна запись.\n"), ("notes.md", "# Заметки\n\nМысли, выводы и опыт по темам.\n"), ("places.md", "# Где что находится\n\nСерверы, сайты, аккаунты, документы. Пароли – в их хранилище, здесь только место.\n")]
    } else {
        [("RULES.md", include_str!("../skill/start/RULES.md")), ("decisions.md", "# Decisions\n\nWhat was chosen and why. A record is edited in place: one topic, one record.\n"), ("notes.md", "# Notes\n\nThoughts, conclusions and experience by topic.\n"), ("places.md", "# Where things are\n\nServers, sites, accounts, documents. Passwords stay in their storage, here is only the place.\n")]
    };
    for (n, b) in files { fs::write(at.join(n), b)?; }
    fs::write(at.join("wiki.json"), format!("{}\n", serde_json::to_string_pretty(&json!({ "title": l!("Knowledge base", "База знаний"), "rules": "RULES.md", "index": { "file": "index.md" }, "aside": ["raw"], "fresh": { "research": 90 } }))?))?;
    let mut b = Bases::read()?;
    let k = b.add(&at.display().to_string(), name)?;
    b.save()?;
    check::write_index(&Base::read(&k)?)?;
    let (name, at) = (&k.name, system::short(&k.path));
    say(l!("The base “{name}” is in {at}", "База «{name}» лежит в {at}"));
    Ok(())
}

fn tab(word: Option<&str>) -> Result<()> {
    use herdr::State;
    let was = herdr::state()?;
    match word {
        Some("off") => { herdr::take()?; say(l!("The Knowledge tab is gone from Herdr, the pages stay", "Вкладки «Знания» в Herdr больше нет, страницы остались")) }
        Some(w) => bail!("wiki-kit herdr [off], {w}"),
        None if was == State::None => bail!(l!("The tab stands in the window of herdr-kit, and it is not on this computer: https://github.com/KirillSachkov/herdr-kit", "Вкладка живёт в окне herdr-kit, а его на этом компьютере нет: https://github.com/KirillSachkov/herdr-kit")),
        None => { herdr::put()?; let key = if cfg!(target_os = "macos") { "⌘⇧K" } else { "Alt+Shift+K" }; say(if was == State::On { l!("The Knowledge tab stands in Herdr, at the top right, {key}", "Вкладка «Знания» стоит в Herdr, справа вверху, {key}") } else { l!("Done: the Knowledge tab is at the top right of Herdr, {key}", "Готово: вкладка «Знания» справа вверху в Herdr, {key}") }) }
    }
    Ok(())
}

fn skill(word: Option<&str>) -> Result<()> {
    use life::Skill;
    let was = life::skill_state()?;
    let name = life::NAME;
    match (word, was) {
        (Some("off"), Skill::Theirs | Skill::Same) => bail!(l!("The skill {name} here is not the one this program has put, so it stays", "Скилл {name} здесь поставила не эта программа, поэтому он остаётся")),
        (Some("off"), _) => { life::skill_take()?; say(l!("The skill {name} is gone", "Скилла {name} больше нет")) }
        (Some(w), _) => bail!("wiki-kit skill [off], {w}"),
        (None, Skill::Theirs) => bail!(l!("Your agents already have another skill {name}, it is not replaced. The text of this one: https://github.com/KirillSachkov/wiki-kit/tree/main/skill/llm-wiki", "У агентов уже есть другой скилл {name}, он не заменён. Текст этого: https://github.com/KirillSachkov/wiki-kit/tree/main/skill/llm-wiki")),
        (None, Skill::Same) => say(l!("The agents already have this skill {name}, put by another program", "Этот скилл {name} у агентов уже есть, его поставила другая программа")),
        (None, _) => { life::skill_put()?; say(l!("Done: the agents have the skill {name}. It appears in a new chat", "Готово: скилл {name} у агентов есть. Он появится в новом чате")) }
    }
    Ok(())
}

fn help() -> String {
    l!("wiki-kit: a knowledge base of plain Markdown files

  wiki-kit add <folder> [--name N]   connect a folder, one of Obsidian too
  wiki-kit new <folder>              an empty base to start with
  wiki-kit list, use <base>, drop <base>
  wiki-kit where, rules              the folder of the base, the file with its rules

  wiki-kit search \"words\"            --all with the archive, --in <folder>, --limit N
  wiki-kit files [words]             the documents it keeps and the pages about them
  wiki-kit links <page>              who links to it and where it leads
  wiki-kit check                     broken links, old pages, the table of contents
  wiki-kit index                     write the table of contents anew

  wiki-kit open [page]               in the browser: search, pages, the graph
  wiki-kit herdr [off]               the Knowledge tab in Herdr
  wiki-kit skill [off]               the skill llm-wiki for the agents
  wiki-kit lang en|ru|auto, upgrade, uninstall

  --base <name or folder>  another base, --json  for programs", "wiki-kit: база знаний из обычных файлов Markdown

  wiki-kit add <папка> [--name N]    подключить папку, из Obsidian тоже
  wiki-kit new <папка>               пустая база для начала
  wiki-kit list, use <база>, drop <база>
  wiki-kit where, rules              папка базы, файл с её правилами

  wiki-kit search \"слова\"            --all вместе с архивом, --in <папка>, --limit N
  wiki-kit files [слова]             документы базы и страницы о них
  wiki-kit links <страница>          кто на неё ссылается и куда ведёт она
  wiki-kit check                     битые ссылки, устаревшие страницы, оглавление
  wiki-kit index                     собрать оглавление заново

  wiki-kit open [страница]           в браузере: поиск, страницы, граф
  wiki-kit herdr [off]               вкладка «Знания» в Herdr
  wiki-kit skill [off]               скилл llm-wiki для агентов
  wiki-kit lang en|ru|auto, upgrade, uninstall

  --base <имя или папка>  другая база, --json  для программ")
}
