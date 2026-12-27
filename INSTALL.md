# Installing wiki-kit with an agent

English · [Русский](INSTALL.ru.md)

For the agent that installs, updates or removes it.

1. **Look.** `wiki-kit list` answers: the program is here, go to step 4.
2. **Ask** whether they want the skill alone or the program too, and which folder, by “Choose” in [skill/llm-wiki/setup.md](skill/llm-wiki/setup.md#1-choose). The skill alone: put the folder `skill/llm-wiki` where step 5 says, make the base by its “The folder and its rules”, then step 6.
3. **Put the program.** One file goes to `~/.local/bin`, in Windows to `%LOCALAPPDATA%\Programs\wiki-kit`.

   ```sh
   curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh     # macOS, Linux
   irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex          # Windows, PowerShell
   ```

   It says when that folder is missing from `PATH`; add it for the user's shell. Where scripts from the network are forbidden, take the archive and `SHA256SUMS` from the [latest release](https://github.com/KirillSachkov/wiki-kit/releases/latest), check the sum and run `wiki-kit setup` from it. With Rust: clone the repository and run `./install.sh`.
4. **Connect the base.** `wiki-kit add FOLDER`, or `wiki-kit new FOLDER` for an empty one, by [setup.md](skill/llm-wiki/setup.md#2-the-folder-and-its-rules). Then `wiki-kit check`.
5. **Put the skill.** `wiki-kit skill` gives `llm-wiki` to Claude Code, Codex and other agents that read `~/.agents/skills`. A skill of that name that is already here stays. When the user keeps skills with `skl`: `skl get KirillSachkov/wiki-kit@llm-wiki`, then place it as they say. Without the program: one copy in `~/.agents/skills/llm-wiki` and a link to it from `~/.claude/skills`.
6. **Lead the agents to the base:** a short section in the user's own instructions, by [setup.md](skill/llm-wiki/setup.md#4-lead-the-agents-to-it).
7. **Offer the tab.** When the user has herdr-kit: `wiki-kit herdr`.
8. **Show it.** `wiki-kit open`. Tell the user the folder, the number of pages and links, and what `wiki-kit check` found.

Update: `wiki-kit upgrade`. Remove: `wiki-kit uninstall`; the pages stay, and so does the section about the base in the user's own instructions for agents: take it out after asking.
