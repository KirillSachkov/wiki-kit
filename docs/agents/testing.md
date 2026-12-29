# Testing strategy

Write a failing behaviour test first for a new feature or a fix, see it fail for the expected reason, then implement.

These seams are agreed; ask the owner only about a new kind of seam:

- **The program**: its commands, the questions of the windows (`ask`), the page's server, what it puts into Herdr and the agents' folders, run as a process on made-up pages in a home of its own. `tests/cli.rs`, `cargo test --release --locked <name>`.
- **The logic of the windows**: functions of `herdr/wiki-kit/model.js`, without drawing. `tests/model.test.mjs`, `node --test tests/*.test.mjs`.
- **Drawing in `web/` and `herdr/`** has no tests: it is looked at by [verify.md](verify.md), the state before the change included.

One test covers one risk. Which tests are worth keeping, removing one, flaky ones: [tests.md](../../.agents/skills/pipeline/tests.md) of the `pipeline` skill. While building run what the change touches; the checks of [the settings](project-settings.md) once at the end.

Tests may use only invented pages, written in the test or by `tests/seed.mjs`, never a real base. `Home` in `tests/cli.rs` gives each test its folders.
