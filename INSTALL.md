# Installing wiki-kit with an agent

English · [Русский](INSTALL.ru.md)

For the agent that installs, updates or removes it.

1. **Look.** `wiki-kit list` answers: the program is here, go to step 3.
2. **Put the program.** One file goes to `~/.local/bin`, in Windows to `%LOCALAPPDATA%\Programs\wiki-kit`.

   ```sh
   curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh     # macOS, Linux
   irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex          # Windows, PowerShell
   ```

   It says when that folder is missing from `PATH`; add it for the user's shell. Where scripts from the network are forbidden, take the archive and `SHA256SUMS` from the [latest release](https://github.com/KirillSachkov/wiki-kit/releases/latest), check the sum and run `wiki-kit setup` from it. With Rust: clone the repository and run `./install.sh`.
3. **Connect the base.** Follow “Connect” in [skill/llm-wiki/setup.md](skill/llm-wiki/setup.md#connect): it asks the user for the folder and checks it.
4. **Offer the skill.** `wiki-kit skill` gives `llm-wiki` to Claude Code, Codex and other agents that read `~/.agents/skills`. A skill of that name that is already here stays. When the user keeps skills with `skl`: `skl get KirillSachkov/wiki-kit@llm-wiki`, then place it as they say.
5. **Offer the tab.** When the user has herdr-kit: `wiki-kit herdr`.
6. **Show it.** `wiki-kit open`. Tell the user the folder, the number of pages and links, and what `wiki-kit check` found.

Update: `wiki-kit upgrade`. Remove: `wiki-kit uninstall`; the pages stay, and so does a line about the base in the user's own instructions for agents: take it out after asking.
