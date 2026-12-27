# Changelog

English · [Русский](CHANGELOG.ru.md)

## [0.5.2] - 2026-12-27

- The skill `llm-wiki` answers for the base alone. It knows what belongs there and no longer says where the rest should go, neither in the rules of a new base nor in the section for the general instructions.

## [0.5.1] - 2026-12-27

- How agents work – rules, skills, workflow, how a project is run – no longer goes into the base. The agent writes it into the instructions of the project or the general ones and does not offer to record it. The rules of a new base and the section that setting up adds to the general instructions say the same.

## [0.5.0] - 2026-12-27

- The skill `llm-wiki` is a third shorter and says one thing in one place: the order of steps, while your `RULES.md` says what lies where. The commands stand in one table, with and without the program.
- It names no other skill. Where ideas go is a line of your rules: by default a file each in `ideas/`.
- Setting up is one message with proposals – folder, program, Git – and one answer.
- The skill in Russian, for people: [docs/llm-wiki.ru.md](docs/llm-wiki.ru.md).

## [0.4.1] - 2026-12-27

- Setting up asks what you want: the skill alone, which is enough to begin, or the skill with the program, and says what differs.
- The agent puts a short section about the base into your general instructions, in the language of that file: where the base is, when to open it, what to save and what to ask. You see the text first.

## [0.4.0] - 2026-12-26

- The skill asks the board of tasks (`task-kit`), when there is one, for ideas and tasks on the topic, and leaves ideas to it.
- The base keeps documents, not only pages: `wiki-kit files` lists them, the search finds them by the words of their page, the tab in Herdr and the page in the browser have a list of files and open them. `check` names the files no page tells about.
- The skill puts a document into the base itself: what it says on a page, the file beside it in `attachments/`.
- The skill is shorter: how to keep a document stands in a file of its own, read only when there is one to keep.
- The graph in Herdr opens in the right panel, and a button spreads it over the whole window. A page stands under the map, or beside it in a wide panel; after the whole window the tab goes on with the same page.

## [0.3.0] - 2026-12-26

- The skill works without the program too: `files.md` says how to make a base, find a page and keep the contents with plain files.
- A new base keeps a file for each idea in `ideas/`, with its status, instead of one page for all of them.

## [0.2.1] - 2026-12-26

- The archive (`aside` in `wiki.json`) is off the graph for good: neither its pages nor its links are drawn, and the switch in the legend is gone. The tab and the search still have it.

## [0.2.0] - 2026-12-26

- Everything is faster. Pages that have not changed are read once: on 900 pages the base opens in 15 ms instead of 20 and a search takes 22 ms instead of 30–60; on 10 000 pages it is 50 ms instead of 150.
- The tab and the page in the browser search with every letter, without a pause before it.
- The graph in Herdr is made ready beforehand and opens at once; moving it costs the window two to three times less. An edit that changes no links leaves the picture as it is.
- Long folders open at once in full, and `Recent` shows 300 pages.
- The tab hears of a changed page from the system within half a second instead of asking every three.
- Clearing the search in the tab brings the list of pages back at once.
- The skill says when a record gets a file of its own and when a page is split, and tells agents to open every page that fits the question.

## [0.1.1] - 2026-12-26

- The skill tells agents to read the whole page behind a hit, to ask when the thing chosen was not named, and to use the base's own commands for saving when its rules name them.
- `wiki-kit skill` recognises the same skill put by a skill library.

## [0.1.0] - 2026-12-26

The first version.

- Connect any folder with Markdown files, a vault of Obsidian too, or start an empty base.
- Search with forms of words in English and Russian, slips and exact addresses.
- A graph of links by files and their real links, with colours by folders.
- `check`: broken links with their lines, old pages, pages without links. `index`: the table of contents.
- The base in the browser: `wiki-kit open`.
- The Knowledge tab in Herdr with the graph in a window: `wiki-kit herdr`.
- The skill `llm-wiki` for agents: `wiki-kit skill`.

[Unreleased]: https://github.com/KirillSachkov/wiki-kit/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/KirillSachkov/wiki-kit/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/KirillSachkov/wiki-kit/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/KirillSachkov/wiki-kit/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/KirillSachkov/wiki-kit/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/KirillSachkov/wiki-kit/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/KirillSachkov/wiki-kit/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/KirillSachkov/wiki-kit/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/KirillSachkov/wiki-kit/releases/tag/v0.1.0
