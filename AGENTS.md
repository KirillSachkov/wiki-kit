# wiki-kit

A knowledge base of plain Markdown files: the program `wiki-kit` in Rust, a tab for Herdr in JavaScript, a page for the browser, and the skill `llm-wiki` for agents. The pages themselves belong to the person and lie elsewhere.

This repository is public. Code, tests, pictures and commits use invented names: `shop`, `site`. Commits and issues are in Russian, everything for agents in English. Tasks and ideas are Issues, their labels and rules: [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md).

## Where things are

| Task | Read |
| --- | --- |
| What a page, a link, a colour is; `wiki.json` | `src/base.rs`, `tests/cli.rs` |
| What is remembered between runs | `src/base.rs`, `pages` and `Base::texts`: files of the cache, by the size and time of each page |
| Search | `src/search.rs`: passages, word forms, slips, exact addresses |
| Where the dots of the graph stand | `src/graph.rs`, kept in the cache |
| A question of a window | `src/ask.rs`: one JSON question, one answer, the same for Herdr and the browser |
| The page in the browser, its key | `src/web.rs`, `web/` |
| The tab in Herdr | `src/herdr.rs`, `herdr/wiki-kit/`; the contract is “Tabs of other mods” in the `docs/architecture.md` of [herdr-kit](https://github.com/KirillSachkov/herdr-kit) |
| Installing, updating, the skill | `src/life.rs`, `install.sh`, `install.ps1` |
| What agents are told | `skill/llm-wiki/`, with the `writing-for-agents` skill; in Russian for people `docs/llm-wiki.ru.md`, changed in the same commit |
| Why it is so | [docs/decisions.md](docs/decisions.md) |

## Rules

- A file that is no page is a document: listed, found by its page, opened, never read (`Doc` in `src/base.rs`).
- Only files that exist are pages and only links that stand in their text are links. A broken one is a line of the check, never a dot of the graph.
- The program writes into a base only the table of contents, and only when asked; `new` fills an empty folder.
- Rules of one person live in the `RULES.md` of their base, so the skill stays the same for everybody.
- `herdr/wiki-kit/model.js` is run by the tab and by the page in the browser: logic without drawing goes there, with a test.
- Herdr stops a drawing that takes long, and handing it the paths of a graph takes tens of milliseconds. They are built a piece at a time in `map.js`, and each lies in a view of its own that is drawn once; moving the graph draws only `Map_.view`. A press heard by such a view redraws that view alone, so the window is told with the `cx` of its own task.
- Speed is a feature: a question on 900 pages stays under 25 ms, a frame of the moved graph under a millisecond of script. The bench counts frames in `/tmp/frames.jsonl` of the container.
- Every text a person sees stands in both languages side by side: `l!("…", "…")` in Rust, `L('…', '…')` in JavaScript. Documents are pairs, `X.md` and `X.ru.md`.

## Work

1. `cargo test --release` and `node --test tests/*.test.mjs`. Tests run the real program in a folder of their own with `WIKI_KIT_CONFIG_DIR`, `WIKI_KIT_CACHE_DIR`, `WIKI_KIT_BIN`, `HERDR_APP_HOME`; use the same to try something by hand, on a base from `node tests/seed.mjs <folder>`.
2. After a change in `herdr/`: `bench/bench push`, then look with a mouse, in both themes. After one in `web/`: 390, 820 and 1280 pixels, both themes.
3. Change the document that describes it in the same commit, and `CHANGELOG.md` with `CHANGELOG.ru.md` when a person will notice.
4. Commit and push to `main`, check that CI is green. `./install.sh` puts the build on this computer.

Release: the version in `Cargo.toml`, `cargo build` for `Cargo.lock`, a section `## [x.y.z] - date` in both changelogs, one commit; with CI green `git tag vX.Y.Z && git push origin vX.Y.Z`. Done when the line from the README installs that version on a clean Linux.
