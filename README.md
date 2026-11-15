# principles-for-repos

The master copy of **Principles for Repositories**, the constitution Jon's repositories adopt. Jon decides every revision.

## Purpose

Founded on 2026-11-15, by Jon's decisions in a mudsong interview of that day (`PURP-1`):

- **Purpose class:** necessary support. The benefit that justifies it is cheaper constitution reads in every repository that adopts the constitution.
- **Displaces:** about three sessions of mudsong's work while the first revision here is drafted. `arkham-unfolded` and `netrunner-unfolded` continue beside it.
- **Expansion:** none planned. Each later amendment comes as its own issue.
- **Visibility:** private, because its issues cite private repositories. Making it public would first need a license and a scrub of those issues.

| Path | What it is |
|---|---|
| `docs/principles/principles-for-repos.md` | The current revision, whole |
| `CLAUDE.md` | Agent instructions; `AGENTS.md` is a symlink to it |
| `docs/agents/` | How agents use the issue tracker and the triage labels |

The history before this repository existed came from Jon's Desktop: one commit per saved revision, in the order written, dated when each was saved. From `2026-08-22.1` on, each revision is tagged with its label, so `git diff 2026-08-27.2 2026-09-30.1` shows what a revision changed.

## Adopting a revision

`ADOPT-1` and `ADOPT-3` govern this; the steps are what they ask for.

1. Copy the file byte for byte to `docs/principles/principles-for-repos.md` in the adopting repository. Check it with `cmp` against the tagged revision here.
2. Replace the bootstrap block in that repository's root `CLAUDE.md` with the block between the `BEGIN` and `END` markers in section 2, unchanged. Root `AGENTS.md` stays a symlink to `CLAUDE.md`.
3. Reconcile what the new text changes in that repository's active authority, in its own pull request.

A revision is adopted whole or not at all. The previous revision stays in force until the reconciliation is accepted.

## Work

GitHub Issues and pull requests in `joeloverbeck/principles-for-repos` own active work.

## Measuring a revision

The checker implements the mechanical part of [issue #2](https://github.com/joeloverbeck/principles-for-repos/issues/2).
It compares the working tree with a local Git tag; it does not accept an amendment
or judge whether a safeguard survived. Module checks will arrive with the real
modules in ticket #4.

From a full clone, with Git and Rust installed (verified with Rust 1.97.1), run in
the repository root:

```console
cargo run --locked --offline -- --previous 2026-09-30.1
```

The command has no third-party Rust dependencies and needs no network access.
The named tag must exist locally; a shallow clone may need `git fetch --tags`
first. Missing files, tags or unsupported reading syntax fail with a diagnostic.
No file is changed. Exit status is 0 for mechanical checks passing, 1 for measured
violations, and 2 for invalid input or execution failure.

The report gives each reference event's rule bytes, their union plus definitions
once, the bootstrap size, the whole core size, and added or removed identifiers.
Each measurement includes approximate tokens (bytes divided by four, rounded up)
and its change from the tag. A historical revision lacking a dedicated event
trigger has no comparable total: the report says `previous unavailable`, rather
than treating missing reading as zero.

Counting uses UTF-8 bytes exactly as stored. A rule starts at a
`### NAMESPACE-NUMBER — Title` heading and ends before the next Markdown heading;
the `Normative definitions` section follows the same boundary. The bootstrap
includes its marker lines and the end marker's trailing newline. Required-reading
bullets use `- Before ...: read ...` and backtick-delimited rule identifiers;
historical namespace references expand to their rules. The three reference
events retain the existing prefixes `- Before accepting or activating`,
`- Before using a test`, and `- Before merge,`. Missing or duplicate reference
events, unknown or unclosed references, malformed rule headings, and duplicate
rule identifiers are errors. Namespace expansion is for measurement only: the
current working tree fails unless every core rule is named directly by a reading
trigger. A whole-constitution trigger does not substitute for those direct names.

The unchanged 2026-09-30.1 text deliberately fails the new 32,000-byte reading
budget and direct-name requirement. Its measured total is **94,528 bytes**,
including 9,617 definition bytes.
The interview quoted **94,583**: its standalone AGENT-5 count includes the next
55-byte section heading, while its namespace totals exclude section headings.
The test pins both the literal heading-boundary total and the quoted historical
arithmetic. The proposed factual reconciliation is to use 94,528 for like-for-like
comparisons and retain 94,583 as the interview's figure; this does not change the
32,000-byte target or authorize any constitutional edit.

## Checking the checker

Run these in order after edits are finished:

```console
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
```

Tests invoke the public command against the real tagged history and small edits
to temporary local clones. They check counting, identifier changes, the four
current failure conditions, and fail-closed input handling. A compact artificial
routing block, retaining every real rule and definition byte, checks direct-name
coverage, deduplication, and the successful exit path; it is not a candidate
constitution or evidence of safeguard preservation. Tests leave no
fixtures or generated output in the repository. A green suite verifies the
checker, while running the checker on the old constitution still exits 1.
