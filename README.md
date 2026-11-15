# principles-for-repos

The master copy of **Principles for Repositories**, the constitution Jon's repositories adopt. Jon decides every revision.

| Path | What it is |
|---|---|
| `docs/principles/principles-for-repos.md` | The current revision, whole |
| `CLAUDE.md` | Agent instructions; `AGENTS.md` is a symlink to it |

The history before this repository existed came from Jon's Desktop: one commit per saved revision, in the order written, dated when each was saved. From `2026-08-22.1` on, each revision is tagged with its label, so `git diff 2026-08-27.2 2026-09-30.1` shows what a revision changed.

## Adopting a revision

`ADOPT-1` and `ADOPT-3` govern this; the steps are what they ask for.

1. Copy the file byte for byte to `docs/principles/principles-for-repos.md` in the adopting repository. Check it with `cmp` against the tagged revision here.
2. Replace the bootstrap block in that repository's root `CLAUDE.md` with the block between the `BEGIN` and `END` markers in section 2, unchanged. Root `AGENTS.md` stays a symlink to `CLAUDE.md`.
3. Reconcile what the new text changes in that repository's active authority, in its own pull request.

A revision is adopted whole or not at all. The previous revision stays in force until the reconciliation is accepted.

## Work

GitHub Issues and pull requests in `joeloverbeck/principles-for-repos` own active work.
