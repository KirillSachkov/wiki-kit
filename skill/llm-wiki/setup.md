# Setting up a base

Done when a new chat in another project says where the base is and when it opens it.

## 1. Choose

One message with your advice, one answer from the person.

| Choice | Propose | Or |
| --- | --- | --- |
| Which folder | The one that holds their notes already, a vault of Obsidian too: nothing in it changes | An empty one, where they say |
| The program `wiki-kit` | The skill alone, to begin: any editor opens the pages | With the program: a quick search by the forms of words, a check of every link, a table of contents that writes itself, the pages and their graph in the browser. For many pages, or to look at the base themselves. It can come any day, the pages stay as they are |
| Git | A private repository: a history of changes and a copy elsewhere | A plain folder |

## 2. The folder and its rules

`RULES.md` in the folder says what lies where and how to save. The person may change any line of it.

- **They have notes.** Read the folders, write the table “it is – goes to” from what is there, how to save, the language of the pages. Show it before you write.
- **An empty base.** With the program `wiki-kit new FOLDER` makes it. Without it: `RULES.md` from [this text](https://github.com/KirillSachkov/wiki-kit/blob/main/skill/start/RULES.md) or [the Russian one](https://github.com/KirillSachkov/wiki-kit/blob/main/skill/start/RULES.ru.md), with “correct `index.md`, check the links you touched” in place of the commands in its last line; `decisions.md`, `notes.md`, `places.md`, each with a heading and a sentence on what it is for; `index.md` with one line a page, `- [Name](path.md) – what is inside`. Other pages appear with their first record.

## 3. The program, when they want it

The install line is in https://github.com/KirillSachkov/wiki-kit/blob/main/INSTALL.md: one file in the person's folder of programs. Then `wiki-kit add FOLDER` and `wiki-kit check`: tell the numbers and what is broken, repair what they agree to.

## 4. Lead the agents to it

A new chat finds the base through the instructions the person's agents read in every project: `~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md`, or the one file these lead to. Add a short section there, a line for each rule, in the language of that file:

- the full path of the base, kept by the skill `llm-wiki`;
- open it before advising or choosing for me; for an address, a person or a document the project does not have; before and after research;
- save the conclusions of research yourself;
- offer to record my decision about my life, work or money and wait for my yes; record the rest when I ask;
- how agents work and how a project is run goes into instructions like this file or the project's own, never into the base and without an offer;
- what concerns one project goes into that project.

Correct an older rule that says otherwise. Show the exact text, ask what they want different, write after their yes.

The skill for all agents of this computer: `wiki-kit skill`, or the library that keeps their skills.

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

## Change, update, remove

- Another order: edit `RULES.md`, the next chat works by it.
- The tab in Herdr: `wiki-kit herdr`, away with `wiki-kit herdr off`.
- `wiki-kit upgrade` updates the program, the tab in Herdr and the skill.
- `wiki-kit uninstall` removes the program, its settings, tab and skill. The pages stay.

The window does not open or shows an old page: `wiki-kit stop`, then `wiki-kit open`.
