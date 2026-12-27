//! The program as a person and a window meet it: a home of its own, made-up pages, whole commands.
use serde_json::{Value, json};
use std::{fs, io::{Read, Write}, net::TcpStream, path::{Path, PathBuf}, process::{Command, Output}};
use tempfile::TempDir;

struct Home { dir: TempDir }
impl Home {
    fn new() -> Home { Home { dir: tempfile::tempdir().unwrap() } }
    /// A home with the base `shop` in it.
    fn shop(pages: &[(&str, &str)]) -> Home {
        let h = Home::new();
        for (p, text) in pages { h.write(&format!("shop/{p}"), text); }
        h.ok(&["add", h.at("shop").to_str().unwrap()]);
        h
    }
    fn at(&self, p: &str) -> PathBuf { self.dir.path().join(p) }
    fn write(&self, p: &str, text: &str) { let at = self.at(p); fs::create_dir_all(at.parent().unwrap()).unwrap(); fs::write(at, text).unwrap(); }
    fn read(&self, p: &str) -> String { fs::read_to_string(self.at(p)).unwrap() }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_wiki-kit"));
        c.args(args).current_dir(self.dir.path()).env("HOME", self.dir.path()).env("USERPROFILE", self.dir.path()).env("LC_ALL", "en_US.UTF-8").env_remove("WIKI_KIT_BASE")
            .env("WIKI_KIT_CONFIG_DIR", self.at("config")).env("WIKI_KIT_CACHE_DIR", self.at("cache")).env("WIKI_KIT_BIN", self.at("bin")).env("HERDR_APP_HOME", self.at("herdr"));
        c
    }
    fn run(&self, args: &[&str]) -> Output { self.command(args).output().unwrap() }
    fn ok(&self, args: &[&str]) -> String {
        let o = self.run(args);
        assert!(o.status.success(), "{args:?}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    }
    fn fails(&self, args: &[&str]) -> String { let o = self.run(args); assert_eq!(o.status.code(), Some(2), "{args:?}"); String::from_utf8(o.stderr).unwrap() }
    fn ask(&self, q: Value) -> Value { serde_json::from_str(&self.ok(&["ask", &q.to_string()])).unwrap() }
    fn check(&self) -> Value { serde_json::from_slice(&self.run(&["check", "--json"]).stdout).unwrap() }
    fn found(&self, args: &[&str]) -> Vec<String> {
        let mut all = vec!["search", "--json"];
        all.extend(args);
        let v: Value = serde_json::from_str(&self.ok(&all)).unwrap();
        v["hits"].as_array().unwrap().iter().map(|h| h["path"].as_str().unwrap().to_owned()).collect()
    }
}
fn links(h: &Home, page: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(&h.ok(&["links", page, "--json"])).unwrap();
    v["links"].as_array().unwrap().iter().map(|l| l["path"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_link_is_one_that_stands_in_the_text_and_leads_to_a_file() {
    let h = Home::shop(&[
        ("a.md", "# A\n\n[b](topics/b.md) [again](topics/b.md#second) [space](topics/c%20d.md) [site](https://example.com) [mail](mailto:a@example.com)\n\n```\n[not a link](nowhere.md)\n```\n\n`[nor this](nowhere.md)`\n"),
        ("topics/b.md", "# B\n\n## Second\n\n[up](../a.md) [picture](../pictures/one.png) [folder](../pictures)\n"),
        ("topics/c d.md", "# C d\n"),
        ("pictures/one.png", "x"),
        ("node_modules/x/readme.md", "# Not a page\n"),
        (".hidden/x.md", "# Not a page\n"),
    ]);
    assert_eq!(links(&h, "a.md"), ["topics/b.md", "topics/c d.md"]);
    let c = h.check();
    assert_eq!((c["pages"].as_u64(), c["links"].as_u64(), c["ok"].as_bool()), (Some(3), Some(3), Some(true)));
    let v: Value = serde_json::from_str(&h.ok(&["links", "topics/b.md", "--json"])).unwrap();
    assert_eq!(v["linked_from"], json!([{ "path": "a.md", "title": "A", "line": 3 }]));
}

#[test]
fn links_of_obsidian_find_their_page() {
    let h = Home::shop(&[
        ("start.md", "---\nup: \"[[Delivery]]\"\ntags: [x]\n---\n# Start\n\n[[delivery|How it goes]] [[deep/Same name]] [[Delivery#Prices]] [[Nobody]] ![[pic.png]]\n"),
        ("topics/Delivery.md", "# Delivery\n\n## Prices\n"),
        ("other/deep/Same name.md", "# One\n"),
        ("Same name.md", "# Two\n"),
        ("pic.png", "x"),
    ]);
    assert_eq!(links(&h, "start.md"), ["topics/Delivery.md", "other/deep/Same name.md"]);
    assert_eq!(h.check()["broken"], json!([{ "page": "start.md", "line": 7, "link": "Nobody", "missing": "file" }]));
}

#[test]
fn check_names_the_line_of_a_broken_link_and_ends_with_one() {
    let h = Home::shop(&[("a.md", "# A\n\nText\n[gone](gone.md)\n[no heading](b.md#none) [heading](b.md#срок-доставки)\n"), ("b.md", "# B\n\n## Срок доставки\n"), ("c.md", "# C\n")]);
    let o = h.run(&["check"]);
    assert_eq!(o.status.code(), Some(1));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("a.md:4  leads nowhere: gone.md"), "{text}");
    assert!(text.contains("a.md:5  no such heading: b.md#none"), "{text}");
    assert!(text.contains("Pages without links: 1 (c.md)") && text.contains("2 broken"), "{text}");
}

#[test]
fn search_knows_forms_of_words_slips_and_exact_addresses() {
    let h = Home::shop(&[
        ("wiki.json", r#"{ "aside": ["archive"] }"#),
        ("decisions.md", "# Решения\n\n- Письма покупателям отправляем через одну службу.\n\n- Оплату по частям пока не подключаем: дорого.\n"),
        ("places.md", "# Places\n\nThe server is shop-01.example.com, the panel is https://panel.example.com/shop\n"),
        ("delivery.md", "# Delivery\n\nCustomers finish an order when the delivery date is seen.\n"),
        ("archive/old.md", "# Old\n\nA warehouse in another town.\n"),
    ]);
    assert_eq!(h.found(&["отправка письма покупателю"])[0], "decisions.md");
    assert_eq!(h.found(&["подключить оплату"])[0], "decisions.md");
    assert_eq!(h.found(&["delivrey"])[0], "delivery.md");
    assert_eq!(h.found(&["shop-01.example.com"]), ["places.md"]);
    assert_eq!(h.found(&["https://panel.example.com/shop"]), ["places.md"]);
    // A word the base does not know does not hide what the other one finds.
    assert_eq!(h.found(&["delivery zeppelin"])[0], "delivery.md");
    assert!(h.found(&["zeppelin"]).is_empty());
    // The archive answers when nothing else does, and says so.
    assert!(h.ok(&["search", "warehouse"]).contains("Only in what is kept aside"));
    assert!(h.found(&["--in", "archive", "order"]).is_empty());
    let v: Value = serde_json::from_str(&h.ok(&["search", "--json", "delivery date"])).unwrap();
    assert_eq!((v["hits"][0]["line"].as_u64(), v["hits"][0]["path"].as_str()), (Some(3), Some("delivery.md")));
}

#[test]
fn the_table_of_contents_follows_the_pages() {
    let h = Home::shop(&[
        ("wiki.json", r#"{ "title": "Shop", "index": { "file": "index.md", "intro": "intro.md" }, "aside": ["archive", "intro.md"], "about": { "b.md": "What b is for" } }"#),
        ("intro.md", "# The shop\n\nRead me first.\n"), ("a.md", "# A [1]\n\nFirst words of a.\n"), ("b.md", "# B\n\nx\n"), ("topics/c d.md", "---\nsummary: Of c\n---\n# C\n"), ("archive/old.md", "# Old\n"),
    ]);
    assert_eq!(h.check()["index_is_old"], "index.md");
    h.ok(&["index"]);
    assert_eq!(h.read("shop/index.md"), "# The shop\n\nRead me first.\n\n## /\n\n- [A ［1］](a.md) · First words of a.\n- [B](b.md) · What b is for\n\n## topics\n\n- [C](topics/c%20d.md) · Of c\n");
    assert_eq!(h.check()["ok"], true);
    assert!(h.ok(&["index"]).contains("up to date"));
}

#[test]
fn old_pages_and_the_review_are_named() {
    let h = Home::shop(&[("wiki.json", r#"{ "fresh": { "now.md": 14, "research": 100000 }, "reviewed": "2020-01-31" }"#), ("now.md", "# Now\n\nChecked 01.02.2020.\n\n[x](research/x.md)\n"), ("research/x.md", "# X\n\nChecked 2020-02-01.\n")]);
    let c = h.check();
    assert_eq!(c["old"][0]["page"], "now.md");
    assert_eq!(c["old"].as_array().unwrap().len(), 1);
    assert_eq!(c["review_days"].as_i64().unwrap() - c["old"][0]["days"].as_i64().unwrap(), 1);
    assert_eq!(c["ok"], true);
}

#[test]
fn several_bases_and_none() {
    let h = Home::new();
    assert_eq!(h.ask(json!({ "ask": "look" }))["none"], true);
    assert!(h.fails(&["where"]).contains("wiki-kit add"));
    for n in ["one/wiki", "two/wiki"] { h.write(&format!("{n}/a.md"), "# A\n"); h.ok(&["add", n]); }
    let list = h.ok(&["list"]);
    assert!(list.contains("  one-wiki") && list.contains("* two-wiki"), "{list}");
    h.ok(&["use", "one-wiki"]);
    assert!(Path::new(h.ok(&["where"]).trim()).ends_with("one/wiki"));
    assert!(Path::new(h.ok(&["where", "--base", "two-wiki"]).trim()).ends_with("two/wiki"));
    h.ok(&["drop", "one-wiki"]);
    assert!(h.at("one/wiki/a.md").is_file());
    assert!(Path::new(h.ok(&["where"]).trim()).ends_with("two/wiki"));
    fs::remove_dir_all(h.at("two")).unwrap();
    assert_eq!(h.ask(json!({ "ask": "look" }))["gone"], "two-wiki");
}

#[test]
fn an_empty_base_is_whole_from_the_start() {
    let h = Home::new();
    h.ok(&["new", "notes"]);
    assert_eq!(h.check()["ok"], true);
    assert!(Path::new(h.ok(&["rules"]).trim()).ends_with("notes/RULES.md"));
    assert!(h.fails(&["new", "notes"]).contains("not empty"));
}

#[test]
fn a_window_gets_the_base_its_graph_and_a_page() {
    let h = Home::shop(&[("a.md", "# A\n\n[b](b.md) <b>bold</b> <script>alert(1)</script>\n"), ("b.md", "# B\n\n[a](a.md)\n"), ("c.md", "# C\n")]);
    let look = h.ask(json!({ "ask": "look" }));
    assert_eq!((look["pages"].as_array().unwrap().len(), &look["edges"], &look["alone"]), (3, &json!([0, 1, 1, 0]), &json!([2])));
    assert_eq!(h.ask(json!({ "ask": "look", "have": look["stamp"] })), json!({ "same": true }));
    let one = h.ask(json!({ "ask": "graph" }));
    assert_eq!(one["at"].as_array().unwrap().len(), 6);
    fs::remove_dir_all(h.at("cache")).unwrap();
    assert_eq!(h.ask(json!({ "ask": "graph" }))["at"], one["at"], "the same base is drawn the same");
    let page = h.ask(json!({ "ask": "page", "path": "a.md", "html": true }));
    assert_eq!((&page["in"][0]["path"], &page["out"][0]["path"]), (&json!("b.md"), &json!("b.md")));
    assert!(!page["html"].as_str().unwrap().contains("<script"), "{page}");
    assert!(h.ask(json!({ "ask": "page", "path": "../config/config.json" }))["error"].is_string());
    h.write("shop/c.md", "# C\n\n[a](a.md)\n");
    assert_ne!(h.ask(json!({ "ask": "look", "have": look["stamp"] }))["same"], true);
}

#[test]
fn the_base_keeps_documents_beside_their_pages() {
    let h = Home::shop(&[("contracts.md", "# Rent of the office\n\n[The contract](attachments/contracts/office%202026.pdf) until May.\n"), ("photos.md", "# Photos\n\n[All](attachments/photos/)\n"), ("attachments/contracts/office 2026.pdf", "%PDF"), ("attachments/photos/one.png", "x"), ("lost.csv", "a,b"), ("raw/old.json", "{}"), (".secret/key.txt", "x"), ("wiki.json", r#"{"aside":["raw"]}"#)]);
    let names = |args: &[&str]| { let mut all = vec!["files", "--json"]; all.extend(args); let v: Value = serde_json::from_str(&h.ok(&all)).unwrap(); let mut l: Vec<String> = v.as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap().to_owned()).collect(); l.sort(); l };
    assert_eq!(names(&[]), ["attachments/contracts/office 2026.pdf", "attachments/photos/one.png", "lost.csv"]);
    // By the words of the page and of the link, in any form.
    for q in ["rents", "contract", "office pdf"] { assert_eq!(names(&[q]), ["attachments/contracts/office 2026.pdf"], "{q}"); }
    assert_eq!(names(&["old", "--all"]), ["raw/old.json"]);
    assert_eq!(h.check()["loose"], json!(["lost.csv"]));
    assert!(h.ok(&["links", "contracts"]).contains("office 2026.pdf"));
    let look = h.ask(json!({ "ask": "look" }));
    let row = look["files"].as_array().unwrap().iter().find(|f| f[0] == "attachments/contracts/office 2026.pdf").unwrap().clone();
    assert_eq!((row[1].clone(), look["pages"][row[3].as_u64().unwrap() as usize][0].clone()), (json!(4), json!("contracts.md")));
    assert_eq!(h.ask(json!({ "ask": "page", "path": "contracts.md" }))["files"][0]["inside"], "attachments/contracts/office 2026.pdf");
    assert_eq!(h.ask(json!({ "ask": "search", "words": "contract" }))["files"], json!(["attachments/contracts/office 2026.pdf"]));
    // A document that came or went is news for a window.
    h.write("shop/new.txt", "x");
    assert_ne!(h.ask(json!({ "ask": "look", "have": look["stamp"] }))["same"], true);
}

#[test]
fn what_is_remembered_is_never_older_than_the_files() {
    let h = Home::shop(&[("a.md", "# First\n\nabout delivery [b](b.md)\n"), ("b.md", "# Second\n\nabout payment\n")]);
    let kept = |start: &str| fs::read_dir(h.at("cache")).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_str().unwrap().starts_with(start)).unwrap();
    // Enough pages for the texts to be kept too, once they are read a second time.
    for i in 0..20 { h.write(&format!("shop/more/{i}.md"), &format!("# More {i}\n\nabout warehouses\n")); }
    for _ in 0..2 { assert_eq!(h.found(&["delivery"]), ["a.md"]); }
    let titles = || h.ask(json!({ "ask": "look" }))["pages"].as_array().unwrap().iter().take(2).map(|p| p[1].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(titles(), ["First", "Second"]);
    #[cfg(unix)] for f in ["pages-", "texts-"] { use std::os::unix::fs::PermissionsExt; assert_eq!(fs::metadata(kept(f)).unwrap().permissions().mode() & 0o777, 0o600, "{f}"); }

    h.write("shop/a.md", "# Changed\n\nabout discounts\n");
    assert_eq!(titles(), ["Changed", "Second"]);
    assert_eq!((h.found(&["discounts"]), h.found(&["delivery"])), (vec!["a.md".to_owned()], vec![]));
    fs::remove_file(h.at("shop/a.md")).unwrap();
    assert_eq!((titles()[0].as_str(), h.found(&["discounts"]).len(), h.found(&["payment"]).len()), ("Second", 0, 1));

    // A spoiled cache is read as none.
    for f in ["pages-", "texts-"] { for spoiled in [&b""[..], b"\xff\xff\xff\x7fnonsense", b"\x04\0\0\0ab"] {
        fs::write(kept(f), spoiled).unwrap();
        assert_eq!((h.found(&["payment"]), titles()[0].as_str()), (vec!["b.md".to_owned()], "Second"));
    } }
    h.ok(&["uninstall"]);
    assert!(!h.at("cache").exists() && h.at("shop/b.md").exists());
}

#[test]
fn a_picture_of_the_graph_stands_until_pages_or_links_change() {
    let h = Home::shop(&[("a.md", "# A\n\n[b](b.md)\n"), ("b.md", "# B\n")]);
    let shape = || { let v = h.ask(json!({ "ask": "look" })); (v["shape"].clone(), v["stamp"].clone()) };
    let first = shape();
    assert_eq!(h.ask(json!({ "ask": "graph" }))["shape"], first.0);
    h.write("shop/a.md", "# Another name\n\nmore words, [the same link](b.md)\n");
    let second = shape();
    assert!(second.0 == first.0 && second.1 != first.1);
    h.write("shop/b.md", "# B\n\n[c](c.md)\n");
    h.write("shop/c.md", "# C\n");
    assert_ne!(shape().0, first.0);

    // What is kept aside has no place there and moves nobody.
    let before = h.ask(json!({ "ask": "graph" }));
    h.write("shop/wiki.json", r#"{ "aside": ["raw"] }"#);
    h.write("shop/raw/x.md", "# X\n\n[c](../c.md) [b](../b.md)\n");
    let after = h.ask(json!({ "ask": "graph" }));
    assert_eq!((&after["at"].as_array().unwrap()[..6], &after["size"][3]), (&before["at"].as_array().unwrap()[..], &json!(0.0)));
    assert_eq!(h.ask(json!({ "ask": "look" }))["groups"].as_array().unwrap().iter().map(|g| g["count"].as_u64().unwrap()).sum::<u64>(), 3);
}

#[test]
fn the_tab_comes_to_herdr_and_goes_without_a_trace() {
    let h = Home::shop(&[("a.md", "# A\n")]);
    assert!(h.fails(&["herdr"]).contains("herdr-kit"));
    let layout = format!("{}\n", serde_json::to_string_pretty(&json!({ "id": "top", "children": [{ "id": "panel-body", "active": "files", "children": [{ "id": "files" }] }] })).unwrap());
    let keys = "{\n  \"layout:kit\": {\n    \"cmd-j\": \"kit.x\"\n  }\n}\n";
    h.write("herdr/layouts/kit.json", &layout);
    h.write("herdr/keys.json", keys);
    h.ok(&["herdr"]);
    assert!(h.read("herdr/layouts/kit.json").contains("mods/wiki-kit/book.svg") && h.read("herdr/keys.json").contains("kit.tab-wiki-kit"));
    assert!(h.read("herdr/mods/wiki-kit/place.js").contains("\"lang\":\"en\""));
    h.ok(&["lang", "ru"]);
    assert!(h.read("herdr/mods/wiki-kit/place.js").contains("\"lang\":\"ru\""));
    h.ok(&["herdr", "off"]);
    assert_eq!((h.read("herdr/layouts/kit.json"), h.read("herdr/keys.json")), (layout, keys.to_owned()));
    assert!(!h.at("herdr/mods/wiki-kit").exists());
}

#[test]
fn the_skill_of_somebody_else_stays() {
    let h = Home::new();
    h.ok(&["skill"]);
    assert!(h.read(".agents/skills/llm-wiki/SKILL.md").contains("name: llm-wiki") && h.at(".claude/skills/llm-wiki/setup.md").is_file());
    h.write(".claude/skills/llm-wiki/SKILL.md", "mine\n");
    assert!(h.fails(&["skill"]).contains("not replaced"));
    assert!(h.fails(&["skill", "off"]).contains("stays"));
    h.ok(&["uninstall"]);
    assert_eq!(h.read(".claude/skills/llm-wiki/SKILL.md"), "mine\n");
    // The same text from a skill library: said so, and left to it.
    for d in [".agents", ".claude"] { for f in ["SKILL.md", "setup.md", "documents.md"] { h.write(&format!("{d}/skills/llm-wiki/{f}"), &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("skill/llm-wiki").join(f)).unwrap()); } }
    assert!(h.ok(&["skill"]).contains("already have this skill"));
    assert!(h.fails(&["skill", "off"]).contains("stays"));
}

#[test]
fn a_skill_from_before_a_new_file_is_still_ours() {
    let h = Home::new();
    h.ok(&["skill"]);
    // What an earlier version left: fewer files, other words, and its own mark in the settings.
    let old = "the skill of an earlier version\n";
    let mut mark = 0xcbf2_9ce4_8422_2325u64;
    // And one more file, which is no longer part of it.
    for b in old.bytes().chain([0]).chain(old.bytes()).chain([0]) { mark = (mark ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3); }
    for d in [".agents", ".claude"] {
        fs::remove_dir_all(h.at(&format!("{d}/skills/llm-wiki"))).unwrap();
        for f in ["SKILL.md", "files.md"] { h.write(&format!("{d}/skills/llm-wiki/{f}"), old); }
    }
    let settings = fs::read_dir(h.at("config")).unwrap().map(|e| e.unwrap().path()).find(|p| fs::read_to_string(p).unwrap().contains("\"skill\"")).unwrap();
    let mut s: serde_json::Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    s["skill"] = format!("{mark:016x}").into();
    fs::write(&settings, s.to_string()).unwrap();
    h.ok(&["skill"]);
    assert!(h.at(".claude/skills/llm-wiki/documents.md").is_file() && !h.at(".claude/skills/llm-wiki/files.md").exists() && h.read(".agents/skills/llm-wiki/SKILL.md").contains("name: llm-wiki"));
}

#[test]
fn setup_puts_the_program_and_uninstall_takes_only_it() {
    let h = Home::shop(&[("a.md", "# A\n")]);
    h.ok(&["setup"]);
    let put = h.at("bin").join(if cfg!(windows) { "wiki-kit.exe" } else { "wiki-kit" });
    assert!(put.is_file());
    h.ok(&["setup"]);
    h.ok(&["skill"]);
    h.write("config/other.txt", "not ours");
    h.ok(&["uninstall"]);
    assert!(!put.exists() && !h.at(".claude/skills/llm-wiki").exists() && !h.at("config/config.json").exists());
    assert!(h.at("shop/a.md").is_file() && h.at("config/other.txt").is_file());
}

fn http(port: u16, head: &str, body: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "{head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    out
}
#[test]
fn the_page_in_the_browser_answers_only_its_person() {
    let h = Home::shop(&[("a.md", "# A\n"), ("one.svg", "<svg/>"), ("папка/договор 1.pdf", "%PDF"), ("page.html", "<script>1</script>"), (".git/config", "x")]);
    h.write("secret.svg", "<svg/>");
    let at = h.ok(&["open", "--print", "a"]);
    assert!(at.trim().ends_with("#/page/a%2Emd"), "{at}");
    let port: u16 = at.split(':').nth(2).unwrap().split('/').next().unwrap().parse().unwrap();
    let key = at.split("key=").nth(1).unwrap().split('#').next().unwrap();
    let host = format!("Host: 127.0.0.1:{port}");
    let cookie = format!("Cookie: wiki-kit-{port}={key}");
    let code = |head: String, body: &str| http(port, &head, body).split(' ').nth(1).unwrap().to_owned();
    let look = r#"{"ask":"look"}"#;
    assert_eq!(code(format!("GET / HTTP/1.1\r\n{host}"), ""), "403");
    assert_eq!(code(format!("GET /?key=00 HTTP/1.1\r\n{host}"), ""), "403");
    assert_eq!(code(format!("GET /?key={key} HTTP/1.1\r\n{host}"), ""), "303");
    assert_eq!(code(format!("POST /ask HTTP/1.1\r\n{host}\r\n{cookie}"), look), "200");
    assert_eq!(code(format!("POST /ask HTTP/1.1\r\n{host}\r\n{cookie}\r\nOrigin: http://shop.example"), look), "403");
    assert_eq!(code(format!("POST /ask HTTP/1.1\r\nHost: shop.example\r\n{cookie}"), look), "403");
    let picture = |p: PathBuf| code(format!("GET /file?path={} HTTP/1.1\r\n{host}\r\n{cookie}", p.to_str().unwrap().replace('\\', "%5C").replace(' ', "%20")), "");
    assert_eq!((picture(h.at("shop/one.svg")), picture(h.at("secret.svg"))), ("200".into(), "404".into()));
    let file = |p: &str| http(port, &format!("GET /file?path={p} HTTP/1.1\r\n{host}\r\n{cookie}"), "");
    let pdf = file("%D0%BF%D0%B0%D0%BF%D0%BA%D0%B0/%D0%B4%D0%BE%D0%B3%D0%BE%D0%B2%D0%BE%D1%80%201.pdf");
    assert!(pdf.contains("application/pdf") && pdf.contains("inline") && pdf.ends_with("%PDF"), "{pdf}");
    assert!(file("page.html").contains("attachment"), "a page of somebody else runs nowhere");
    for p in ["../secret.svg", ".git/config", "", "%D0%BF%D0%B0%D0%BF%D0%BA%D0%B0"] { assert!(file(p).starts_with("HTTP/1.1 404"), "{p}"); }
    assert!(http(port, &format!("GET /file?path=one.svg HTTP/1.1\r\n{host}"), "").starts_with("HTTP/1.1 403"));
    assert_eq!(h.ok(&["open", "--print"]).split("key=").nth(1).unwrap().trim(), key, "one page for all");
    h.ok(&["stop"]);
    assert!(!h.at("cache/server.json").exists());
}
