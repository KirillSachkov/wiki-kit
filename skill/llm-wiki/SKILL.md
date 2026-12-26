---
name: llm-wiki
description: The person's knowledge base – one folder of linked Markdown pages with who they are, their decisions and reasons, addresses of servers, sites and accounts, ideas, notes and research by topic. Use before advising or choosing for them, for an address, before and after research or the analysis of a video or article, to record («запиши», «зафиксируй», «сохрани в вики», “write this down”), to save or find an idea, when a discussion ends in a decision worth keeping, to check or tidy the base, and to connect, open or show it («открой базу знаний», «покажи граф», “set up a knowledge base”).
---

# LLM Wiki

A knowledge base is a folder of Markdown pages that link to each other. The person speaks in ordinary words in any project; you choose the page and say in one line where it went. The program `wiki-kit` finds the base, searches it and checks its links.

Begin with two commands:

- `wiki-kit where` prints the folder of the base.
- `wiki-kit rules` prints the path of this person's own rules. Read that file: it says what lies where, how to save, and what differs from this page. Where the two differ, the rules win.

When the command is missing:

- The folder of the base is known from the person's instructions: read `RULES.md` in it and work with file tools and the commands it names.
- Otherwise, and when no base is connected: follow [setup.md](setup.md).

When the base cannot be reached, say so and go on with what does not depend on it.

## Read

1. Open the page the rules name for the question. When none fits, run `wiki-kit search "a few words"`. It understands word forms and slips. `--all` adds what the base keeps aside: archives, raw material. `--in <folder>` narrows it. A hit shows one line: read the whole page it stands on before you answer. A question often touches two or three topics: open every page that fits.
2. `wiki-kit links <page>` shows who links to a page and where it leads: the way to what else is known on the topic.
3. A decision is a strong argument with a date. Check that its reason still holds, and take today's facts (prices, versions, options) from the web. A better option may win: name the old decision and what has changed.
4. In the answer name the decision, its date and its reason. When the base has nothing on the choice, say so in a few words.

## Research

An answer put together from several sources, or the analysis of a video, article or repository.

1. **Before.** Open the page of the topic. Start from its conclusions and its list of what is left, then search beyond them.
2. **Answer** the person first.
3. **After.** Save it yourself, unless they asked for no record. Extend the page of the topic; a new page only when none covers it. The page holds the conclusions, each with its evidence and link, then what was read, then what is left to read. Correct conclusions that no longer hold, refresh the date in the first paragraph, and put costly raw material (a transcript) into its own page, linked from the topic.
4. End with one line naming the page.

One fact looked up on the way stays out, and so does research that serves a single project: it belongs to that project. A conclusion of research becomes the person's decision only when they say so. A subagent returns its findings to you, and you make the one edit.

## Record

**When.** The person asks to write something down: write at once. They decide or conclude something they will need again: end your answer with one line offering the record, word for word, and write after their yes. Silence means no; ask once.

**What.** Only what the person said or confirmed. A password or key stays in its storage: record where that is.

**Where.** By the rules of the base. What affects one project goes to that project, what is wider to the base, one record in one place.

Give a file of its own to what lives its own life: an idea with a status, a person, a transcript. What is read together stays on one page of the topic, however long. Split that page when it holds two topics people ask about separately, and link the halves. Each page has one line in the contents that says what is inside, so that the next agent chooses it without opening.

**How.** Search first. Change the entry on the topic in place and keep the replaced choice as “before: … (date)”. A decision holds what was chosen, why, the date and, if there is one, the condition to look at it again. When the reason or the thing chosen was never said, ask once. Route each point of mixed notes separately.

**Links.** Link a page to those it rests on or continues, with ordinary relative links: `[Delivery](../topics/delivery.md)`. A base from Obsidian keeps its `[[wikilinks]]`. The graph shows exactly these links, so a link is made where a reader would follow it.

## Save

Commands that the rules name for the table of contents or the check stand in place of these.

1. `wiki-kit index`, when `wiki.json` of the base has `index`.
2. `wiki-kit check`. Repair the links you broke; it names the page and the line.
3. Keep the change the way the rules say: a commit, a sync, or nothing.

Done when the check shows no broken links of yours, the topic has one current entry, and the person sees what was written and where.

## Go through the base

Runs when the person asks. When `check` says it is time, offer it in one line and finish their task first.

1. Take the list from `wiki-kit check --json`: broken links, pages whose date is old, pages without links. Then read the decisions, notes, ideas and topic pages.
2. List what is outdated, said twice, lost its reason, belongs to one project, or waits for no one. For each give a proposal: fix, move, delete, leave.
3. Edit what the person confirms and put today's date into `reviewed` in `wiki.json`.

## Show

| The person wants | Command |
| --- | --- |
| To see the base and its graph in the browser | `wiki-kit open`, one page: `wiki-kit open <page>` |
| A tab in the window of Herdr | `wiki-kit herdr`, away with `wiki-kit herdr off` |
| Another base for a while | `--base <name or folder>` with any command; for good `wiki-kit use <name>` |
| Connect, tidy, colour, update or remove | [setup.md](setup.md) |
