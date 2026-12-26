# Connecting and keeping a base

## Install the program

The person may do without it: [files.md](files.md). The install line is in https://github.com/KirillSachkov/wiki-kit/blob/main/INSTALL.md. It puts one file, `wiki-kit`, into the person's folder of programs and touches nothing else. Done when `wiki-kit version` answers.

## Connect

Ask the person one question: which folder holds their notes, or should an empty base be made, and where?

- A folder with Markdown files, a vault of Obsidian too: `wiki-kit add <folder>`. Nothing in it changes.
- None yet: `wiki-kit new <folder>` makes pages for decisions, notes and places, `RULES.md` and `wiki.json`; an idea gets its own file in `ideas/`.

Then `wiki-kit check`, and tell the person the numbers and what is broken. Repair only what they agree to.

For a base without `RULES.md`, offer one: read its folders, write a table “it is – goes to” from what is already there, how to save (Git or not), the language of the pages. Show it before you write.

## wiki.json

Lies in the folder of the base; every line may be left out.

```json
{
  "title": "Shop",
  "rules": "RULES.md",
  "aside": ["raw", "archive"],
  "colors": { "topics": "#d49a00" },
  "index": { "file": "index.md", "intro": "intro.md" },
  "about": { "people.md": "Who we work with" },
  "fresh": { "now.md": 14, "research": 90 },
  "reviewed": "2026-12-25",
  "review": 30
}
```

| Line | Means |
| --- | --- |
| `aside` | Folders and pages kept but not read first: search takes them with `--all`, the graph leaves them out |
| `colors` | Colours of the graph by folder; without it the groups of Obsidian, then colours of its own |
| `index` | `wiki-kit index` writes the table of contents into this file, after the text of `intro`. Never edit that file by hand |
| `about` | A line for the table of contents, for a page whose first paragraph does not say what it is for |
| `fresh` | After how many days the date in the first paragraph is old |
| `reviewed`, `review` | When the person last went through the base, and how often to |

## Update, remove

- The tab in Herdr: `wiki-kit herdr`, away with `wiki-kit herdr off`.
- `wiki-kit upgrade` updates the program, the tab in Herdr and the skill.
- `wiki-kit uninstall` removes the program, its settings, tab and skill. The pages stay.
- The skill: `wiki-kit skill` puts it for Claude Code, Codex and other agents of this computer. When a skill library manages their skills (`skl`), add it there instead: `skl get KirillSachkov/wiki-kit@llm-wiki`.

The window does not open or shows an old page: `wiki-kit stop`, then `wiki-kit open`.
