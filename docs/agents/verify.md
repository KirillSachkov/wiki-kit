# Verify here

Facts for `verify-app`. The stand is a build of the checkout with made-up pages and folders of its own, so no real base and no installed program is touched.

## Start

From the root of the checkout, at the SHA to verify:

```sh
cargo build --release --locked
S="$PWD/.evidence/stand"; [ ! -x "$S/wiki-kit" ] || "$S/wiki-kit" stop; rm -rf "$S"; mkdir -p "$S"
node tests/seed.mjs "$S/shop" 200 en    # or ru
cat > "$S/wiki-kit" <<END
#!/bin/sh
unset WIKI_KIT_BASE
export HOME="$S" USERPROFILE="$S" LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 WIKI_KIT_CONFIG_DIR="$S/config" WIKI_KIT_CACHE_DIR="$S/cache" WIKI_KIT_BIN="$S/bin" HERDR_APP_HOME="$S/app"
exec "$PWD/target/release/wiki-kit" "\$@"
END
chmod +x "$S/wiki-kit"
"$S/wiki-kit" add "$S/shop"
```

The revision is the checkout's: `git rev-parse HEAD`, with `git status --short` empty. `version` names only the number of the release.

After a rebuild run `.evidence/stand/wiki-kit stop`, then delete `.evidence/stand/cache`, in this order: `stop` finds the page by a file there. Open the page anew, its address is another one. Why: the running page and the pages already read are told apart by the number of the release, so a build of the same number answers with the old ones.

Stop: `.evidence/stand/wiki-kit stop`, the page's process ends within five seconds; then `rm -rf .evidence/stand`.

## Drive

- **Command line**: `.evidence/stand/wiki-kit <command>`, such as `search delivery`, `links topics/delivery.md`, `files`, `check`. The bare `wiki-kit` is the installed one, with the owner's base.
- **Page**: `.evidence/stand/wiki-kit open --print` starts the server and prints the address with its key; open it with `agent-browser` in a session of your own. Without `--print` it opens in the owner's browser. It ends by itself after half an hour without a question.

| The item needs | How to get it |
| --- | --- |
| Another page, a broken link, an old date in a text | Edit the files in `.evidence/stand/shop`, then `check`; the page notices by itself or after a reload |
| A table of contents, pages that grow old | `"index": { "file": "contents.md" }`, `"fresh": { "topics": 3 }` in `shop/wiki.json`, then `check`, `index` |
| A file changed long ago | `touch -t 202601150900 <file>` |
| A large base, to measure a question | `node tests/seed.mjs .evidence/stand/big 900`, `add` it, then time `ask '{"ask":"search","words":"delivery"}'` from the second call on |
| An empty base | `.evidence/stand/wiki-kit new .evidence/stand/empty` |
| The skill as people get it | `.evidence/stand/wiki-kit skill` puts it into `.agents/skills` and `.claude/skills` of the stand, `skill off` takes it away |
| The files of the tab, without Herdr | `mkdir -p .evidence/stand/app/layouts && echo '{"id":"panel-body","children":[]}' > .evidence/stand/app/layouts/kit.json`, then `herdr`, `herdr off` |
| Installing and removing | `.evidence/stand/wiki-kit setup` puts the build into `.evidence/stand/bin`, `uninstall` takes away all but the pages |
| Russian texts | `.evidence/stand/wiki-kit lang ru`, and `ru` for the seed |

## Look also at

- The page at 390, 820 and 1280 pixels, in both themes: `agent-browser set media dark` and `light`.
- Both languages of every changed text.
- `herdr/wiki-kit/model.js` is shared: a change there is seen on the page and in the tab.

## Cannot be shown here

- The tab in Herdr. It has a bench in a container, for a change in `herdr/`: `HERDR_KIT=<clone of herdr-kit> bench/bench up`, after an edit `push`, then steps with a mouse through `do`, in both themes. It needs Docker and builds for minutes; the pictures land in `bench/shots/` of that clone, the frames are counted in `/tmp/frames.jsonl` of the container. No clone or no Docker → «не проверено».
- Windows and Linux: CI runs the tests there.
