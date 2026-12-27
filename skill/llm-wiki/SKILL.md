---
name: llm-wiki
description: The person's knowledge base, one folder of linked Markdown pages – who they are, decisions with reasons, documents and details, addresses, notes, research by topic. Use before advising or choosing for them; for an address, a document or their details («дай мои реквизиты», “where is the contract”); before and after research or the analysis of a video or article; to record something or keep a file («запиши», «зафиксируй», «сохрани в базу», “write this down”); when a discussion ends in their decision about their life, work or money; to check, tidy, connect, open or show the base («открой базу знаний», «покажи граф», “set up a knowledge base”).
---

# Knowledge base

A folder of Markdown pages that link to each other, with the person's documents beside them. The person speaks in ordinary words, in any project; you find the page. This page is the order of steps. Two places hold the rest:

| Question | Answer |
| --- | --- |
| **Which folder?** | `wiki-kit where`, or the folder their general instructions name |
| **What lies where, how to save?** | The rules of the base: `wiki-kit rules` prints their path, without the program `RULES.md` in the folder. Read them before the first step. They win over this page |

No base yet, or the person asks to install, connect or change it → [setup.md](setup.md). The base cannot be reached → say so and go on with what does not depend on it.

## Read

1. **Open the page** the rules name for the question; when none fits, search. A hit is one line: read its whole page. A question often touches two or three topics, so open each, and follow the links of a page to what else is known.
2. **A decision is a strong argument with a date.** Name it, its date and its reason in the answer. Check that the reason still holds, and take what changes, like prices and versions, from the web. A better option may win: say what has changed since.
3. **Details and documents** are copied from the page exactly, with the notes that matter for their use, and a file is given as a link to its full path.
4. Nothing on it in the base → say so in a few words.

## Record

**The base holds what the person knows and chose, not how agents work.** A rule for agents, a skill, a workflow, how a project is built or run: write it into the instructions of that project, or into the general ones when it holds everywhere, as part of the task. The base gets neither the record nor an offer of one.

For the rest: they ask → write at once. They decide or conclude something they will need again → end your answer with one line that offers the record, word for word, and write after their yes. Silence means no; ask once.

1. **What**: what the person said or confirmed. Of a password or key, only where it is stored.
2. **Where**: by the rules of the base, one record in one place. What serves one project goes to that project. Of mixed notes each point goes its own way.
3. **Search first**, then change the entry in place and keep the replaced choice as “before: … (date)”. A decision holds what was chosen, why, the date and, if there is one, when to look at it again. The reason was never said → ask once.
4. **A page of its own** for what lives its own life: a person, a document, a large topic. What is read together stays together. Split a page when people ask about its halves separately.
5. **Link** the page to those it rests on or continues, as a reader would follow it: `[Delivery](../topics/delivery.md)`. A base from Obsidian keeps its `[[wikilinks]]`.
6. **A document** – a contract, details, a table, a picture – comes into the base itself: [documents.md](documents.md).
7. [Save](#save) and say in one line what went where.

## Research

An answer put together from several sources, or the analysis of a video, an article or a repository.

1. **Before**: open the page of the topic, start from its conclusions and its list of what is left, then search beyond them.
2. **Answer** the person.
3. **After**: save it yourself, unless they asked for no record. Extend the page of the topic, or make one when none covers it: the conclusions, each with its evidence and link, what was read, what is left to read. Correct what no longer holds, put today's date into the first paragraph. Raw material that was costly to get, like a transcript, gets a page of its own.
4. End with one line that names the page.

One fact looked up on the way stays out, research for a single project goes to that project. Its conclusion becomes the person's decision only by their word. A subagent returns its findings to you, and you make the one edit.

## Save

1. Bring the table of contents up to date: each page has one line that says what is inside, so that the next agent chooses it without opening.
2. Check the links and repair the ones you broke.
3. Keep the change the way the rules say: a commit, a sync, or nothing.

## Tidy

When the person asks. When the check says it is time, offer it in one line after their task.

1. Take what the check names, then read the pages of decisions, notes and topics.
2. List what is outdated, said twice, lost its reason, belongs to one project or says how agents work, each with a proposal: fix, move, delete, leave.
3. Edit what they confirm, and put today's date into `reviewed` in `wiki.json`.

## Commands

Commands the rules name stand in place of these.

| Step | `wiki-kit` | Without it |
| --- | --- | --- |
| Search | `search "a few words"`, `--all` with archives and raw material, `--in FOLDER` | `index.md`, choose by its lines; then `rg -il "stem\|synonym"` with stems of words, in each language the person writes |
| Who links here | `links PAGE` | `rg -l "PAGE"` |
| Documents | `files [words]` | `find . -type f ! -name '*.md' -not -path '*/.*'` |
| Contents | `index`, when `wiki.json` has `index` | The line of the page in `index.md`, by hand |
| Check | `check`, `check --json` | Open each link you wrote and each to a page you moved |
| Show | `open [PAGE]`: the pages and their graph in the browser | Any editor of Markdown; Obsidian draws the graph |
| Another base | `--base NAME` with any command, `use NAME` for good | – |
