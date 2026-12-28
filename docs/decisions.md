# Decisions

English · [Русский](decisions.ru.md)

- **The program is apart from the pages (26.12.2026).** The program is public and the same for everybody; a base is a folder the person names. So one program serves several bases, and a private base never comes near a public repository.
- **Rust (26.12.2026).** A base of 900 pages answers in about 15 ms, so nothing has to run in the background: the tab starts the program for each question.
- **What was read is kept in the cache (26.12.2026).** Pages already taken apart and their texts lie in the cache folder of the user, readable by them alone, and hold for a file while its size and time are the same. Deleting them only makes the next question slower; `uninstall` takes them away.
- **Only real files and real links (26.12.2026).** The graph shows what stands in the folder. A link that leads nowhere is a line of the check.
- **Documents live in the base (26.12.2026).** An agent had written down only where a document lies, and the owner wanted the document itself. So the file lies beside a page that says what is in it. The program reads no PDF: the agent puts the words on the page once, checked against the file, and search, people and other agents read them there.
- **The graph opens in the tab (26.12.2026).** The person's wish: beside the chat first, over the whole window when asked. The panel can be drawn wider by hand, so it never widens on its own.
- **No archive on the graph (26.12.2026).** What is kept aside may be most of a base and hides the pages that are read. The owner found it superfluous, a switch for it too.
- **The tab belongs to this program (26.12.2026).** herdr-kit knows nothing of it beyond the common rules for tabs of other mods.
- **One skill (26.12.2026).** Reading, recording, research and opening the base are one skill, `llm-wiki`: they share the base and its rules, and a second description would take context in every chat. What a person wants otherwise is in the `RULES.md` of the base.
- **The skill names no other skill (27.12.2026).** It sent ideas to a board of tasks when there was one, and somebody without the board read rules about nothing. What belongs where when a person has more than a base stands in their own rules.
- **How agents work is not kept in the base (27.12.2026).** Rules and workflow piled up among the person's decisions, and the agent offered to record more. It reads its instructions in every chat and the base only when needed, so a rule in the base does not work. The skill names this border and nothing past it: where the rest goes is up to the person and their projects.
- **The skill does without the program (26.12.2026).** A base is plain files, so a person may start with the skill alone and take the program when searching by hand gets slow.
- **The page in the browser is local (26.12.2026).** It answers only this computer and needs a key. Reaching a base from a phone needs a decision about who may enter.
- **No search by meaning (26.12.2026).** Word forms and slips are enough so far; a model would cost a download and time at each start.
- **GitHub tests on Linux and Windows, macOS is tested on a Mac before the tag (28.12.2026).** A release needed three Macs of GitHub, and the jobs of a minute started 69 to 88 minutes late. Linux covers nearly the same code. The two archives for macOS are still built on a Mac of GitHub, in one job, so a release waits for one at most.
