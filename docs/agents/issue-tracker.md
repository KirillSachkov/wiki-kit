# Tasks

<!-- tasks: common rules, change them in all projects together -->
A task or an idea is an Issue of this repository. One label says where it stands:

| Label | Meaning |
| --- | --- |
| `idea` | Written down. Not decided yet, or not thought through |
| `todo` | Decided and described: an agent may take it |
| `in-progress` | An agent is at work |
| `waiting` | The owner is needed: to answer, to do something, to look at the result |
| closed | The owner accepted it. Not needed any more: closed as "not planned" |

1. An open Issue has exactly one of these labels; a subtask may go without. Unclear whether it is decided → `idea`.
2. Change the label to `in-progress` first, then start the work.
3. `waiting` comes with a comment: what exactly the owner has to do, with the link.
4. Close after the owner accepted, or at the point this project names below, with the result in a comment.
5. One request is one Issue. Subtasks are made when the owner asks or the process of this project says so.
6. Record what the owner asks to record. What you noticed on the way, name at the end of the answer.

Other labels, like `bug`, say what kind of task it is and stay beside these.
<!-- /tasks -->

- Use `define-task` for a task or spec. Under «Что должно работать» list one observable, repeatable result per line for review and verification.
- An assignment to build authorizes filing the missing Issue for that result. Keep the spec, steps from `plan`, dependencies and evidence on that Issue. This project requires no separate tickets for steps. Create a sub-issue only when the owner requests one for an independently managed result.
- An Issue closes with the delivery of its change, by the merge of its PR, without a PR by hand after the push with the result. Ready work that waits for «вливай» is `waiting`; a remark after the delivery is a new Issue.

Issues and specs for this repo live as GitHub issues. Use the `gh` CLI for all operations.

## Conventions

- **Create an issue** only for a new goal. Use `gh issue create --title "..." --label <state> --body-file -` with a heredoc and the applicable state above.
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'` with appropriate `--label` and `--state` filters.
- **Make an issue a sub-issue of a parent**: `gh issue create --parent <parent> ...`, or `gh issue edit <parent> --add-sub-issue <child>` afterwards. Without sub-issues, put `Part of #<parent>` at the top of the child body.
- **Blocking**: GitHub's **native issue dependencies**, the canonical, UI-visible representation. Add an edge with `gh issue create --blocked-by <n>,<n> ...` or `gh issue edit <child> --add-blocked-by <blocker>`. A ticket is unblocked when every blocker is closed.
- **Count open blockers**: `gh api repos/<owner>/<repo>/issues/<n> --jq .issue_dependencies_summary.blocked_by` (open blockers only; 0 means startable). `gh issue view <n> --json blockedBy` also lists closed blockers, so filter it: `--jq '[.blockedBy.nodes[] | select(.state == "OPEN")] | length'`.
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Change state** with `gh issue edit <number> --remove-label <old> --add-label <new>`. Preserve topical labels.
- **Close**: post the explanation with `gh issue comment <number> --body "..."`, then `gh issue close <number>`, with `--reason "not planned"` when it is not needed. On an already-closed issue, `gh issue close --comment` drops the comment and still exits 0.

Infer the repo from `git remote -v`; `gh` does this automatically when run inside a clone.

## Wording

Name no person, agent, client or model in a title, heading, body or comment, and add no authorship prefix. Write the role (the owner, the reviewer) or address the reader as "you".

## When a skill says "fetch the relevant ticket"

Read it as in **Read an issue** above.
