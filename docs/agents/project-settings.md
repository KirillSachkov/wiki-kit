# Project settings

The `pipeline` skill holds the order of work. Here is what this project decides.

| Question | Here |
| --- | --- |
| Merge | Default for «делай», «сделай» or «реализуй» is Show. Present the checked result and evidence, set [`waiting`](issue-tracker.md) with a link and the decision needed, and stop before merging. «Сделай и влей» or «вливай» authorizes the merge after required checks and review without another confirmation. |
| After the merge | Follow `Test` on `main`. [Release](#release) («выпусти»), install or deploy («задеплой») only when the owner explicitly requests that action. Development instructions take effect in updated checkouts without a product tag. |
| Delivery | Main: a task branch, then `git push origin HEAD:main` as a fast-forward. What a person will notice gets a line under `## [Unreleased]` at the top of `CHANGELOG.md` and `CHANGELOG.ru.md` in the same change; add the heading when the last release took it |
| Workplace | `git fetch origin && git worktree add -b task/<task> ~/Worktrees/wiki-kit/<task> origin/main`, run in the main checkout, the first line of `git worktree list` |
| Checks | `node --test tests/*.test.mjs && cargo test --release --locked && cargo clippy --release --locked --all-targets -- -D warnings && shellcheck install.sh .github/pack.sh bench/bench`: under a minute from a clean checkout |
| CI | A push to `main` runs `test (ubuntu-latest)`, which also installs and removes the packed program, and `test (windows-latest)`. Run the checks on this Mac before every push to `main` and [before the tag](#release), a contributor's PR included. Find the push with `gh run list --workflow Test --event push --branch main --commit $(git rev-parse HEAD) --json databaseId -q '.[0].databaseId'`. Once it appears, run `gh run watch --exit-status <id>`. |
| Verification | `verify-app` with [verify.md](verify.md) |
| Tests | [testing.md](testing.md) |
| Shared between sessions | The installed `wiki-kit` with `~/.config/wiki-kit`, `~/.cache/wiki-kit` and the real bases are the owner's: a task runs its own build by [verify.md](verify.md). The container `wiki-kit-bench` is one for all: `docker ps --filter name=wiki-kit-bench` shows whether somebody has it |

## Routes

Always full here, besides the common list:

- `install.sh`, `install.ps1`, `INSTALL.md`, `skill/llm-wiki/` – readers, `wiki-kit upgrade` and `skl get` use files directly from `main`. Explain this immediate publication before pushing. Merge permission covers it subject to the assignment. For «влей без выпуска», stop before pushing if the push itself would release the change to users. Otherwise merge without tagging.
- `src/life.rs`, `src/herdr.rs`: they write and delete files in a person's home;
- whatever writes into a base: the table of contents, `new`;
- the key and the host check of the page in `src/web.rs`, and which files of a base it gives out.

Contracts of other programs are here the JSON of `ask` and `--json`, `wiki.json`, `config.json`, and the names of commands and options. The words of a printed line are not. The cache is no stored data: it is read anew when it does not fit.

## Release

A tag `vX.Y.Z` runs `Release`: the tests on Linux and Windows, six archives, a GitHub release. The install line and `wiki-kit upgrade` take the latest one; an update also replaces the skill and the Herdr tab the program has put on that computer.

1. What will change: `git log --oneline $(gh release view --json tagName -q .tagName)..origin/main`. Nothing → there is nothing to release: say so.
2. The commit of the version: `Cargo.toml`, `cargo build --release` for `Cargo.lock`, `## [Unreleased]` renamed to `## [X.Y.Z] - date` in both changelogs, and their links at the bottom: a line for the new version, `[Unreleased]` compared from its tag. A new ability raises the second number, the rest the third. As a commit of its own it goes the documents route.
3. The checks on this Mac, on the clean commit of the tag: no job of `Release` runs the tests on macOS. Passed on this very commit already → go on.
4. Release: `git tag vX.Y.Z <commit> && git push origin vX.Y.Z`, then `sleep 10; gh run watch --exit-status $(gh run list --workflow Release --branch vX.Y.Z --json databaseId -q '.[0].databaseId')`, 2–12 minutes. It failed → nothing is published: `gh run rerun <id> --failed` when the check was flaky, otherwise fix `main` and release the next number.
5. Check: `gh release view vX.Y.Z` lists six archives and `SHA256SUMS`, and a clean Linux gets that version:

   ```sh
   docker run --rm ubuntu:22.04 sh -c 'apt-get update -qq && apt-get install -yqq curl >/dev/null 2>&1; curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh && ~/.local/bin/wiki-kit version'
   ```

6. Previous version back: `gh release edit v<previous> --latest`. Whoever has updated keeps the new one until `wiki-kit upgrade`. The pages are not touched by either. A fault in what people read from `main` (the first line of [Routes](#routes)) needs a revert there instead; one in `skill/llm-wiki/` needs both, for a release carries the skill too.

`./install.sh` in a clone puts an unreleased build in place of the installed program: only when the owner asks.

## Clean up

- The stand: “Stop” in [verify.md](verify.md). A bench you started: `bench/bench down`.
- From the main checkout: `git pull --ff-only`, `git worktree remove ~/Worktrees/wiki-kit/<task>`, `git branch -d <branch>`. The build folder and `.evidence/` go with the worktree.
