# wiki-kit

English · [Русский](README.ru.md)

**Your knowledge base in plain Markdown files, for you and your AI agents.** Point it at a folder, a vault of [Obsidian](https://obsidian.md) too, and get fast search, a graph of links, a check of what is broken, a page in the browser and a tab in the window of [Herdr](https://github.com/KirillSachkov/herdr-kit).

![The graph in Herdr: a page, its links and its text](docs/images/graph.png)

## Why

- **Your files stay yours.** Nothing is imported, no database. Connecting a base changes nothing in it.
- **Only what is real.** A dot is a file, a line is a link that stands in its text. A broken link is named with its page and line.
- **Fast.** One program in Rust, about 15 ms for 900 pages and 50 ms for 10 000. Nothing runs in the background.
- **Search that knows words.** Forms of words in English and Russian, slips of the finger, exact addresses and paths. What you keep in the archive comes last.
- **It keeps documents too.** PDF, tables, pictures and any other file lie beside the page that says what is in them: they are found by its words, listed in Files and opened from there.
- **Agents keep it in order.** The skill `llm-wiki` teaches them to look before they advise, to write down what you decide, one record in one place, and to follow the rules of your base.
- **Several bases.** One program for all of them.

No account, no telemetry. The network is used only for installing and updating.

## Start

**With your agent.** Send it this:

```text
Read https://github.com/KirillSachkov/wiki-kit/blob/main/INSTALL.md and connect my knowledge base.
```

**By hand:**

```sh
curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh     # macOS, Linux
wiki-kit add ~/notes        # your folder, or an empty base: wiki-kit new ~/notes
wiki-kit open               # in the browser
```

On Windows the first line is `irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex`.

Then, as you like: `wiki-kit skill` for your agents, `wiki-kit herdr` for the tab.

**Without the program:** the skill alone is enough to begin. Give your agent the folder [skill/llm-wiki](skill/llm-wiki): it keeps the base with plain files, and the program can come later.

## Use

**In the browser:** `wiki-kit open`. Search with `/`, press a dot to read its page, switch folders off in the legend; what you keep in the archive stays off the graph. The page answers only this computer and ends by itself.

![The base in the browser](docs/images/web.en.png)

**In Herdr:** `wiki-kit herdr` puts a “Knowledge” tab beside Files and Changes, ⌘⇧K (Alt+Shift+K on Linux and Windows). It holds the pages, what has changed lately, the files, what is broken and the graph: a pressed dot opens its page under the map, or beside it when the panel is wide, and one button spreads the graph over the whole window. A page goes to the chat with one press. `wiki-kit herdr off` takes the tab away.

![The tab in Herdr](docs/images/tab.png)

**Ask your agent, in any project:**

- “What did we decide about payments, and why?”
- “Write this down.”
- “Look into this article and save the conclusions.”
- “Check the knowledge base.”

**In the terminal:**

```sh
wiki-kit search "return without a call"      # --all with the archive, --in topics, --json for programs
wiki-kit links payments                      # who links to the page and where it leads
wiki-kit files contract                      # the documents of the base and the pages about them
wiki-kit check                               # broken links, old pages; ends with 1 when something is broken
wiki-kit index                               # writes the table of contents
wiki-kit use site                            # another base
```

`wiki-kit help` lists everything.

## What a base is

A folder. Pages are its `.md` files; links are ordinary ones, `[Payments](topics/payments.md)`, and `[[wikilinks]]`. Hidden folders are left alone. Colours come from the groups of Obsidian, or by folders.

A file `wiki.json` in the folder says more, and every line of it may be left out: the title, the archive, colours, the table of contents, after how many days a page is old. All of them are in the [setup guide](skill/llm-wiki/setup.md#wikijson).

## Update, remove

`wiki-kit upgrade` updates the program, the tab and the skill. `wiki-kit uninstall` removes them; your pages stay.

## Development

[AGENTS.md](AGENTS.md) says where things are and how they are checked, [docs/decisions.md](docs/decisions.md) why they are so. License: [MIT](LICENSE).
