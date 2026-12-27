# Установка wiki-kit через агента

[English](INSTALL.md) · Русский

Для агента, который ставит, обновляет или удаляет программу.

1. **Посмотреть.** `wiki-kit list` отвечает: программа уже есть, переходи к шагу 4.
2. **Спросить**, нужен только скилл или ещё и программа: и в какой папке держать базу: раздел Choose в [skill/llm-wiki/setup.md](skill/llm-wiki/setup.md#1-choose). Только скилл: положи папку `skill/llm-wiki`, как сказано в шаге 5, создай базу по её разделу «The folder and its rules», затем шаг 6.
3. **Поставить программу.** Один файл ляжет в `~/.local/bin`, в Windows – в `%LOCALAPPDATA%\Programs\wiki-kit`.

   ```sh
   curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh     # macOS, Linux
   irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex          # Windows, PowerShell
   ```

   Если этой папки нет в `PATH`, программа скажет об этом: добавь её в настройки оболочки. Где скрипты из сети запрещены, возьми архив и `SHA256SUMS` из [последнего релиза](https://github.com/KirillSachkov/wiki-kit/releases/latest), сверь сумму и запусти оттуда `wiki-kit setup`. С Rust: клонируй репозиторий и запусти `./install.sh`.
4. **Подключить базу.** `wiki-kit add ПАПКА` или `wiki-kit new ПАПКА` для пустой, по [setup.md](skill/llm-wiki/setup.md#2-the-folder-and-its-rules). Потом `wiki-kit check`.
5. **Поставить скилл.** `wiki-kit skill` даёт `llm-wiki` агентам Claude Code, Codex и другим, кто читает `~/.agents/skills`. Уже стоящий скилл с этим именем остаётся. Если скиллами управляет `skl`: `skl get KirillSachkov/wiki-kit@llm-wiki`, затем поставь его, куда скажет человек. Без программы: одна копия в `~/.agents/skills/llm-wiki` и ссылка на неё из `~/.claude/skills`.
6. **Привести агентов к базе:** короткий раздел в общих инструкциях человека, по [setup.md](skill/llm-wiki/setup.md#4-lead-the-agents-to-it).
7. **Предложить вкладку.** Если есть herdr-kit: `wiki-kit herdr`.
8. **Показать.** `wiki-kit open`. Назови папку, число страниц и связей и что нашла `wiki-kit check`.

Обновить: `wiki-kit upgrade`. Удалить: `wiki-kit uninstall`; страницы остаются. Раздел о базе в инструкциях агентов тоже остаётся: убери его, спросив человека.
