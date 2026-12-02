# Issue tracker: GitHub

Issues and specifications live in the repository [joeloverbeck/principles-for-repos](https://github.com/joeloverbeck/principles-for-repos/issues). Use the `gh` CLI from this clone, or `--repo joeloverbeck/principles-for-repos` from a session opened in another repository.

GitHub Issues and PRs are the sole active work-control plane. Local documents may support an issue; they do not form a second queue. Publishing a ticket or specification does not activate implementation. Follow the repository constitution and the accepted issue for scope, effort limits, acceptance and publication.

## Conventions

Before the first write of a session, verify that the target resolves to `joeloverbeck/principles-for-repos`. File the constitution's work here; work on adopting a revision is filed in the adopting repository.

- **Create:** `gh issue create --title "..." --body-file <file>`.
- **Read:** `gh issue view <number> --json number,title,body,state,labels,comments`.
- **List:** `gh issue list --state open --json number,title,body,labels,assignees`, with appropriate label or state filters.
- **Parent/child:** create with `gh issue create --parent <parent> ...`, or link an existing child with `gh issue edit <parent> --add-sub-issue <child>`. If native sub-issues are unavailable, put `Part of #<parent>` in the child body and link the child in the parent's task list.
- **Blocking:** `gh issue create --blocked-by <number> ...` or `gh issue edit <child> --add-blocked-by <blocker>`. If unavailable, put `Blocked by: #<number>` at the top of the child body.
- **Comment:** `gh issue comment <number> --body-file <file>`.
- **Labels:** `gh issue edit <number> --add-label <label>` or `--remove-label <label>`; use the mapping and readiness rules in `docs/agents/triage-labels.md`.
- **Close:** post the explanation as a separate comment, then run `gh issue close <number>`.

For multiline bodies and comments, write the exact text to a temporary file and use `--body-file`. Read back the changed issue, comment or labels after a write.

## Publication

A pull request lists exactly what it publishes. A pull request that changes the constitution replaces the file whole, updates the bootstrap in `CLAUDE.md` to match, and merges only after Jon accepts its exact head commit in a comment. The agent then squash-merges it, so each revision is one commit on `main`, and tags that commit with the revision label. No hosted CI runs here, by Jon's choice; the guarded publication command is the check. A revision pull request also updates any instruction that waits for "the next tag", such as the `rule` install line in the README.

For an authorized merge, use the [guarded publication command](publication.md),
which verifies the exact candidate and stops on failed checks or changed inputs.
The operator checks human authority and review findings before invoking it; the
tool cannot infer semantic acceptance from a comment or a passing test.

**PRs as a request surface: no.**

## Proposing work to an adopting repository

At Jon's request, file it in that repository's tracker by its own `docs/agents/issue-tracker.md` (Arkham publishes through `scripts/tools publish issue`). Label it `needs-triage`; it authorizes no work there. In a public repository, describe only that repository and link this one's public issue. Then link each filed issue from this repository's issue.

## Skill instructions

When a skill says "publish to the issue tracker", create a GitHub issue here within the authorized scope. When it says "fetch the relevant ticket", read that issue and its comments.
