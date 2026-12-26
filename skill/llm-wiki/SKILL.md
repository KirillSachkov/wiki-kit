---
name: llm-wiki
description: The person's knowledge base – one folder of linked Markdown pages with who they are, their decisions and reasons, documents and details to copy, addresses of servers, sites and accounts, ideas, notes and research by topic. Use before advising or choosing for them, for an address, for their documents and details («дай мои реквизиты», “where is the contract”), to keep a file («сохрани документ в базу»), before and after research or the analysis of a video or article, to record («запиши», «зафиксируй», «сохрани в вики», “write this down”), to save or find an idea when no task board keeps them, when a discussion ends in a decision worth keeping, to check or tidy the base, and to connect, open or show it («открой базу знаний», «покажи граф», “set up a knowledge base”).
---

# LLM Wiki

A knowledge base is a folder of Markdown pages that link to each other, with the person's documents beside them. The person speaks in ordinary words in any project; you choose the page and say in one line where it went. The program `wiki-kit` finds the base, searches it and checks its links.

Begin with two commands:

- `wiki-kit where` prints the folder of the base.
- `wiki-kit rules` prints the path of this person's own rules. Read that file: it says what lies where, how to save, and what differs from this page. Where the two differ, the rules win.

When the command is missing, work by [files.md](files.md): the base is plain files and needs no program. When the command is there and no base is connected, or the person asks to install or set up, follow [setup.md](setup.md).

When the base cannot be reached, say so and go on with what does not depend on it.

## Read

1. Open the page the rules name for the question. When none fits, run `wiki-kit search "a few words"`. It understands word forms and slips. `--all` adds what the base keeps aside: archives, raw material. `--in <folder>` narrows it. A hit shows one line: read the whole page it stands on before you answer. A question often touches two or three topics: open every page that fits.
2. When the person keeps tasks on a board (skill `work-tasks`), look there too: `task-kit list <words>` shows what they already have in mind or in work on the topic.
3. `wiki-kit links <page>` shows who links to a page and where it leads: the way to what else is known on the topic.
4. A decision is a strong argument with a date. Check that its reason still holds, and take today's facts (prices, versions, options) from the web. A better option may win: name the old decision and what has changed.
5. A question for a document or for details: copy them from the page exactly, with its notes that matter for the use, and give each file as a link to its full path. `wiki-kit files [words]` lists the documents of the base with their paths and pages.
6. In the answer name the decision, its date and its reason. When the base has nothing on the choice, say so in a few words.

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

Give a file of its own to what lives its own life: a person, a document, a transcript, an idea with a status.

An idea is something that can be done one day. With a board of tasks it is a card there: hand it to the skill `work-tasks`. Without one it is a file here. The rules of the base say which. What is read together stays on one page of the topic, however long. Split that page when it holds two topics people ask about separately, and link the halves. Each page has one line in the contents that says what is inside, so that the next agent chooses it without opening.

**How.** Search first. Change the entry on the topic in place and keep the replaced choice as “before: … (date)”. A decision holds what was chosen, why, the date and, if there is one, the condition to look at it again. When the reason or the thing chosen was never said, ask once. Route each point of mixed notes separately.

**Documents.** What the person wants kept – a contract, a certificate, their details, a table, a picture – goes into the base itself: [Keep a document](#keep-a-document).

**Links.** Link a page to those it rests on or continues, with ordinary relative links: `[Delivery](../topics/delivery.md)`. A base from Obsidian keeps its `[[wikilinks]]`. The graph shows exactly these links, so a link is made where a reader would follow it.

## Keep a document

“Save it in the base” means the document, not a note of where it lies. Its words go on a page, the file stands beside the page.

1. **The page says what is in it.** The page of the topic, or a page of its own for a document people ask for by name: a contract, a policy, a certificate. Its file name is short and in Latin letters. Search and agents read pages only, so what the page leaves out is not found. To read the file take what the computer has (`pdftotext`, `pandoc`, `textutil`); a scan is read as a picture.
   - Details to copy (accounts, addresses, numbers): a table or a code block, character for character.
   - A text: the gist, the dates, the sums and who owes what at the top, then the whole text in Markdown.
   - A table: its columns and what follows from it; the rows too, when they fit on a screen.
   - A picture or a scan: what it shows and every word on it; mark what cannot be read.
   - Where it came from, the date it was checked, until when it holds. What you have worked out yourself, a date or a payee the document does not name, is marked as worked out.
2. **The file stands beside it**: `attachments/<name of the page>/<clear-name>.<ext>` next to the page, in its own format, linked from the top of the page. Move nothing away from where the person keeps it: copy. A file you have made yourself from the data is named so on the page, for it is no original.
3. **Compare** the numbers, names and dates on the page with the file, one by one, and open the file by its link. Tell the person of a term that is near or already past.
4. **A new version** takes the place of the file under the same name; the page gets the new date and one line on what has changed. Keep the earlier file while it is still in force.

Stays outside, with its gist and its address on the page: a file over 20 MB, and one that is edited elsewhere, like a shared online document.

Passwords, keys and card codes stay in their storage. The rules of the base say where it is copied to (Git, a server): before the first passport, medical paper, bank statement or paper about somebody else, name those places and ask once. A contract the person has signed is their own.

## Save

Commands that the rules name for the table of contents or the check stand in place of these.

1. `wiki-kit index`, when `wiki.json` of the base has `index`.
2. `wiki-kit check`. Repair the links you broke; it names the page and the line, and the files no page tells about.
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
