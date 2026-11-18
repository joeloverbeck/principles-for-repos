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
| `docs/principles/principles-for-repos.md` | The constitutional core and module-trigger table |
| Other files in `docs/principles/` | Complete specialist modules, bound by the core's revision |
| `CLAUDE.md` | Agent instructions; `AGENTS.md` is a symlink to it |
| `docs/agents/` | How agents use the issue tracker and the triage labels |

The history before this repository existed came from Jon's Desktop: one commit per saved revision, in the order written, dated when each was saved. From `2026-08-22.1` on, each revision is tagged with its label, so `git diff 2026-08-27.2 2026-09-30.1` shows what a revision changed.

## Adopting a revision

`ADOPT-1` and `ADOPT-3` govern this; the steps are what they ask for.

1. Select an accepted tagged revision. Read its core's Modules table against the adopting repository's active work and claims; select every applicable module.
2. Copy the core byte for byte to `docs/principles/principles-for-repos.md`, and each selected module byte for byte beside it, all from that same tag. Compare every copied file with the tagged source, for example with `cmp` against an exported copy.
3. Replace the bootstrap block in root `CLAUDE.md` with the core's block between the `BEGIN` and `END` markers. Change only its `Adopted modules:` line to the adopted filenames, or `none`; all other bytes stay exact. Root `AGENTS.md` stays a symlink to `CLAUDE.md`.
4. Reconcile changes to active authority in the adopting repository's own pull request, including its citations of moved identifiers using the amendment mapping in the revision's issue or pull request. Jon accepts that adoption separately.

The complete adopted text is the exact core plus every complete module named in
the bootstrap. The module-trigger table remains intact even for unadopted
modules. If a new trigger fires, adopt the applicable complete module through the
repository's reconciliation before substantive dependent work. A single revision
binds all files; local trimming, mixed revisions and partial module adoption do
not qualify. The previous adoption stays in force until reconciliation is accepted.

For this first modular revision, mudsong adopts first in its own pull request,
after Jon accepts the master revision's exact head. Its next real ticket records
all triggers hit and the actual reading required, including applicable modules.
That use tests whether the cheaper reference figure helps; other repositories
wait for their own adoption work.

## Work

GitHub Issues and pull requests in `joeloverbeck/principles-for-repos` own active work.

## Measuring a revision

The checker implements the mechanical parts of [issue #2](https://github.com/joeloverbeck/principles-for-repos/issues/2)
and [issue #4](https://github.com/joeloverbeck/principles-for-repos/issues/4).
It compares the working tree with a local Git tag; it does not accept an amendment
or judge whether a safeguard survived. This is the master repository's checker,
where every supplied module is adopted; it is not an adopter validator requiring
files for modules that an adopter has not adopted.

From a full clone, with Git and Rust installed (verified with Rust 1.100.0), run in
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
once, the bootstrap size, the whole text size (core plus all modules), and added
or removed identifiers across that complete text. Reference-event reading stays
core-only; specialist work reads the additional modules its actual claims trigger.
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

Module declarations use a `## Modules` table with `| File | Namespace | Trigger |`
columns, backtick-delimited filenames and namespaces, and nonempty trigger cells.
Every listed file must exist. Every other Markdown file in `docs/principles/` is
a supplied module and must have a row, so deleting a trigger row fails too.
Module rules must use the declared namespace and rule IDs must be unique across
the complete text. The master's `Adopted modules:` line must list its complete
supply, and its whole bootstrap must match `CLAUDE.md` byte for byte. Historical
tags with no module table remain supported.

The checker enforces the 32,000-byte reference ceiling and 5,062-byte bootstrap
ceiling, and reports growth. It cannot judge trigger adequacy, safeguard
preservation, or whether an amendment satisfies `ADOPT-4`'s growth justification:
any reference increase must name the failure requiring it and remove at least
equivalent text elsewhere, even below the ceiling. Those are amendment-review
decisions. Passing checks does not establish semantic equivalence, practical
reading burden or human acceptance.

The unchanged 2026-09-30.1 text deliberately fails the new 32,000-byte reading
budget and direct-name requirement. Its measured total is **94,528 bytes**,
including 9,617 definition bytes.
The interview quoted **94,583**: its standalone AGENT-5 count includes the next
55-byte section heading, while its namespace totals exclude section headings.
The test pins both the literal heading-boundary total and the quoted historical
arithmetic. Jon accepted using 94,528 for like-for-like comparisons while retaining
94,583 as the interview's figure in the
[split-plan decision](https://github.com/joeloverbeck/principles-for-repos/issues/2#issuecomment-6886998005).
That counting correction leaves the 32,000-byte ceiling unchanged.

## Checking the checker

From a clean, committed candidate, run the local verification command:

```console
cargo run --locked --offline --bin repo -- verify 2026-09-30.1
```

It stops at the first failed formatting, Clippy, test, reading-budget or whitespace
check. Each attempt retains output and exit statuses under `target/repo-checks/`,
with its exact head, tree and resolved comparison commit. A changed checkout
invalidates the run. These local logs are not acceptance; quote the result and
reading figures in the PR. For an uncommitted edit, the individual Cargo checks
remain available, but do not constitute publication evidence.

Use the [guarded publication command](docs/agents/publication.md) to merge an
authorized PR. It runs verification itself and checks the candidate again before
merging. No hosted CI is added.

Tests invoke the public command against the real tagged history, the complete
candidate, and minimally broken copies in temporary local clones. They check
counts, identifier changes, required files/triggers, namespace and duplicate-ID
errors, bootstrap adoption, and fail-closed input handling. A temporary local tag
of the actual candidate exercises comparison with a modular predecessor.
A compact artificial
routing block, retaining every real rule and definition byte, checks direct-name
coverage, deduplication, and the successful exit path; it is not a candidate
constitution or evidence of safeguard preservation. Tests leave no
fixtures or generated output in the repository. A green suite verifies the
checker; independent review traces safeguards, and Jon accepts the exact revision.
