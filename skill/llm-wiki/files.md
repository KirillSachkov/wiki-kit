# The base without the program

Everything in the skill holds; these stand in place of its commands. BASE is the folder of the base.

## Find the base

The person's instructions name it (`AGENTS.md`, `CLAUDE.md`, global ones too). When they do not, ask which folder holds their notes, or where to make an empty one. Then add one line to their global instructions, with their yes: “My knowledge base is in BASE. Before advising me, for my addresses and to write something down, use the skill `llm-wiki`.” Without that line the next chat does not find the base.

## Make an empty one

1. `RULES.md` from [RULES.md](https://github.com/KirillSachkov/wiki-kit/blob/main/skill/start/RULES.md), or the [Russian one](https://github.com/KirillSachkov/wiki-kit/blob/main/skill/start/RULES.ru.md). Its last line names commands of the program: write there instead “After an edit: correct `index.md`, check the links you touched”.
2. `decisions.md`, `notes.md`, `places.md`, each with a heading and one sentence saying what it is for. Other pages appear with their first record. A layout the person or a file of theirs describes wins over this one.
3. `index.md`, the contents: one line a page, `- [Name](path.md) – what is inside`.
4. Offer `git init` and a private repository: a history of changes and a copy elsewhere.

## In place of the commands

| Command | Without it |
| --- | --- |
| `wiki-kit rules` | `BASE/RULES.md` |
| `wiki-kit search` | Read `index.md` first and choose pages by their lines. Then `rg -il "stem\|synonym" BASE`, with the stem of a word instead of its form, in each language the person writes |
| `wiki-kit links PAGE` | `rg -l "PAGE" BASE`, by the name of the file |
| `wiki-kit files` | `find BASE -type f ! -name '*.md' -not -path '*/.*'`; the page about a file: `rg -l "NAME" BASE` |
| `wiki-kit index` | Correct the line of the page in `index.md` by hand |
| `wiki-kit check` | Open each link you wrote or whose page you moved |
| `wiki-kit open` | Any editor of Markdown; Obsidian opens the folder as a vault and draws the graph |

A base that has outgrown this (a search takes several tries, links break) is the moment to offer the program: `wiki-kit add BASE` changes nothing in it.
