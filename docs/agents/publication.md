# Local verification and publication

Run from a clean committed checkout of the PR head, with Cargo's dependencies
already available offline and authenticated `gh` access. `origin` must be this
repository's HTTPS or SSH GitHub URL. The command owns only this repository's
checks and publication; it does not operate on adopters.

First inspect the PR's scope and reviews and establish publication authority.
For constitutional changes, Jon must accept the exact head in a comment as
required by [the tracker](issue-tracker.md#publication). A session decision may
be recorded faithfully by the agent. For other work, record the applicable
authorization and exact candidate. The comment must contain the full head SHA.
The command checks that binding, **not the meaning, author or adequacy of the
decision**. Supplying the arguments asserts that the operator checked those facts;
it is not a way to manufacture acceptance.

```console
cargo run --locked --offline --bin repo -- publish PR HEAD BASE COMMENT_ID PREVIOUS_TAG [REVISION]
```

- `PR`: the open, ready pull request targeting `main`.
- `HEAD`: the full accepted/reviewed candidate SHA, also the local clean HEAD.
- `BASE`: the full reviewed `main` SHA; the candidate must contain it.
- `COMMENT_ID`: the numeric ID of the authorization record in this repository.
- `PREVIOUS_TAG`: the immutable revision used for the reading comparison, normally
  the last accepted constitution before the proposed revision.
- `REVISION`: required when files under `docs/principles/` change. It must match
  the core's revision label and must not exist as a local or remote tag. Omit it
  for ordinary tooling/documentation PRs that do not publish a new revision.

The command checks the PR, base, local snapshot and authorization-record binding;
runs formatting, Clippy, tests, the reading checker and whitespace checks; then
rechecks freshness and squash-merges with `--match-head-commit`. Every subprocess
must succeed before the next dependent action. It fetches the merge commit and
compares its tree with the verified tree and its parent with the reviewed base.
Only then, if requested, does it create and push the revision tag and read it back.

Each run saves output/statuses and candidate identities in a new directory under
`target/repo-checks/`. A failed check leaves failure evidence and cannot merge.
There is no reusable success token: publication runs the checks on its own exact
candidate. Copy the result and reading figures (from `reading.log`) into the
existing PR; temporary local logs alone are not a durable handoff.

GitHub's merge operation checks the head atomically but does not provide an atomic
base check. The command checks the base immediately before merge and the merge
parent afterward. If another merge races that interval, it refuses to tag and
reports the mismatch; it cannot undo the merge. Coordinate concurrent publication.

On any error, inspect the PR and logs before retrying. A merge may have succeeded
even if its response or subsequent fetch failed. A tag push may likewise have
reached the remote. Never blindly rerun or force a tag: read the remote PR/ref,
compare identities, and complete only the missing authorized step. A mismatched
published tree needs an explicit inspected correction, not an automatic retry.
After success, fast-forward the main checkout and verify its clean state.

This repository deliberately has no hosted CI. This local publication path is
the guardrail; external manual pushes or merges can bypass it and remain the
operator's responsibility under the same acceptance rules.
