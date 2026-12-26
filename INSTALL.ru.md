# Установка wiki-kit через агента

[English](INSTALL.md) · Русский

Для агента, который ставит, обновляет или удаляет программу.

1. **Посмотреть.** `wiki-kit list` отвечает: программа уже есть, переходи к шагу 3.
2. **Поставить программу.** Один файл ляжет в `~/.local/bin`, в Windows – в `%LOCALAPPDATA%\Programs\wiki-kit`.

   ```sh
   curl -fsSL https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.sh | sh     # macOS, Linux
   irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex          # Windows, PowerShell
   ```

   Если этой папки нет в `PATH`, программа скажет об этом: добавь её в настройки оболочки. Где скрипты из сети запрещены, возьми архив и `SHA256SUMS` из [последнего релиза](https://github.com/KirillSachkov/wiki-kit/releases/latest), сверь сумму и запусти оттуда `wiki-kit setup`. С Rust: клонируй репозиторий и запусти `./install.sh`.
3. **Подключить базу.** Раздел Connect в [skill/llm-wiki/setup.md](skill/llm-wiki/setup.md#connect): спроси папку и проверь её.
4. **Предложить скилл.** `wiki-kit skill` даёт `llm-wiki` агентам Claude Code, Codex и другим, кто читает `~/.agents/skills`. Уже стоящий скилл с этим именем остаётся. Если скиллами управляет `skl`: `skl get KirillSachkov/wiki-kit@llm-wiki`, затем поставь его, куда скажет человек.
5. **Предложить вкладку.** Если есть herdr-kit: `wiki-kit herdr`.
6. **Показать.** `wiki-kit open`. Назови папку, число страниц и связей и что нашла `wiki-kit check`.

Обновить: `wiki-kit upgrade`. Удалить: `wiki-kit uninstall`; страницы остаются. Строка о базе в инструкциях агентов тоже остаётся: убери её, спросив человека.
