# Principles for Repositories

A written constitution for software repositories where AI coding agents do most of the work and one person holds the authority. It says how work is selected, what counts as evidence, who accepts what, and when to stop. The aim is that work does not gain authority through momentum, elegance, local correctness or sunk cost before repairing or abandoning it becomes hard.

This repository is the master copy. Jon ([@joeloverbeck](https://github.com/joeloverbeck)) wrote it for his own repositories and decides every revision. A repository adopts it by copying a tagged revision byte for byte into its own `docs/principles/`. It also places the revision's short bootstrap block in its root `CLAUDE.md`; the block tells the agent which rules to read before which decisions. Anyone may read, copy or adapt the constitution under the [license](#license).

## What's here

| Path | What it is |
|---|---|
| `docs/principles/principles-for-repos.md` | The core: requirements language, the agent bootstrap, definitions, the module-trigger table, and the rules on authority, purpose, work and stopping, evidence, representation, boundaries, agents, operations, publication, foundations and adoption |
| `docs/principles/fidelity.md` (`FID`) | Reproducing behavior governed by external rules, standards, formats or legacy systems |
| `docs/principles/agency-simulation.md` (`SIM`) | Runtime LLM behavior, and agentic, adaptive or simulation claims |
| `docs/principles/search-adaptation.md` (`SEARCH`) | Memory, search, retrieval and ranking, and claims of improvement from feedback or training |
| `docs/principles/evaluators-scores.md` (`EVAL`) | Artificial evaluators and decision-bearing scores |
| `docs/principles/integration.md` (`INT`) | Cross-repository handoffs, imports and exports, private-data mounting and migration |
| `docs/principles/longitudinal.md` (`LONG`) | Mechanisms that depend on later participation and can strand accumulated state |
| `CLAUDE.md` | This repository's own agent instructions, including the bootstrap; `AGENTS.md` is a symlink to it |
| `docs/agents/` | How agents here use the issue tracker, the triage labels and the publication command |
| `.claude/skills/` | Third-party agent skills, not part of the constitution: Matt Pocock's engineering and productivity skills, copied from [`mattpocock/skills`](https://github.com/mattpocock/skills) at `fe3b143`, under its MIT license (`LICENSE-mattpocock-skills`). `.agents/skills/` links to each |
| `src/`, `tests/` | The reading checker, the `rule` reader and the guarded publication command, in Rust |

## Reading the constitution

Start with the core's "Purpose and requirements language". Each rule has an identifier, a `### NAMESPACE-NUMBER — Title` heading, a **Trigger** and a **Rule**. A rule is dormant until its trigger fires. A module has the same force as the core and applies when the core's Modules table says its trigger has fired. The `**Constitution revision:**` line at the top names the revision.

Each accepted revision is a commit on `main` tagged with its label, `YYYY-MM-DD.N`, so `git diff 2026-11-23.1 2026-11-28.1` shows what a revision changed. The history before this repository was founded came from Jon's Desktop: one commit per saved revision, in the order written, dated when each was saved. Tags start at `2026-08-22.1`.

## Reading a rule by ID

`rule <ID>...` prints the calling repository's `**Constitution revision:**` line, a `**Rules:**` line naming the requested IDs, each named rule exactly as its file holds it — from its `### ID — Title` heading to the next heading of any level, without trailing blank lines — and a final `**End of rules:**` line naming the printed IDs (or `(none)` if none matched). Each rule block stays verbatim for quoting in a reading or a brief, while the outer framing makes truncated reads visible.

```console
$ rule WORK-1 INT-1
```

It reads the `docs/principles/` of the working directory, or of the nearest parent directory that holds `docs/principles/principles-for-repos.md`, looking no further than the root of the repository it is in. It never reads this repository's copy, so each repository gets the rules of the revision it adopted. It searches the core and every other Markdown file there, which in an adopting repository are its adopted modules. Exit status is 0 when every ID is found. It is 1 when some ID is in no file: the found rules still print, `**End of rules:**` lists only the printed IDs (or `(none)`), and standard error names each missing ID. It is 2 for no IDs, no core, a core with no revision line, a malformed rule heading, an ID held twice, or an unreadable file; in those cases nothing prints.

Install it once per machine, from a tagged revision that includes it (Rust 1.100.0 or later):

```console
cargo install --locked --git https://github.com/joeloverbeck/principles-for-repos --tag 2026-12-21.1 --bin rule
```

The first tag containing `rule` is `2026-12-21.1`. The tag pins the reader. It reads the calling repository's own revision, including older revisions. In this repository, `cargo run --locked --offline --bin rule -- <ID>...` runs it without installing.

## Adopting a revision

`ADOPT-1` and `ADOPT-3` govern this; the steps are what they ask for.

1. Select an accepted tagged revision. Read its core's Modules table against the adopting repository's active work and claims; select every applicable module.
2. Copy the core byte for byte to `docs/principles/principles-for-repos.md`, and each selected module byte for byte beside it, all from that same tag. Compare every copied file with the tagged source, for example with `cmp` against an exported copy.
3. Replace the bootstrap block in root `CLAUDE.md` with the core's block between the `BEGIN` and `END` markers. Change only its `Adopted modules:` line to the adopted filenames, or `none`; all other bytes stay exact. Root `AGENTS.md` stays a symlink to `CLAUDE.md`.
4. Reconcile changes to active authority in the adopting repository's own pull request, including its citations of moved identifiers using the amendment mapping in the revision's issue or pull request. Jon accepts that adoption separately.

The complete adopted text is the exact core plus every complete module named in the bootstrap. The module-trigger table remains intact even for unadopted modules. If a new trigger fires, adopt the applicable complete module through the repository's reconciliation before substantive dependent work. A single revision binds all files; local trimming, mixed revisions and partial module adoption do not qualify. The previous adoption stays in force until reconciliation is accepted.

To read the adopted rules by ID, the repository's instructions can name the [`rule` reader](#reading-a-rule-by-id) installed from this repository, rather than keep a reader of their own.

## Work

GitHub Issues and pull requests in this repository own active work. A proposed revision replaces the complete core and the affected modules; Jon accepts its exact head before it is merged and tagged. [`docs/agents/issue-tracker.md`](docs/agents/issue-tracker.md) has the conventions.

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
once, the bootstrap size and the whole text size (core plus all modules).
It lists added, removed and modified rule IDs in sorted order, with `(none)`
for an empty list. A rule is modified when its ID occurs on both sides and
any byte of its heading or body changes, including whitespace. Changes outside
rule spans still need review. Reference-event reading stays core-only.
Specialist work reads the additional modules its actual claims trigger.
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

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option. This covers the constitution's text as well as the code. The exception is `.claude/skills/`, which keeps its upstream MIT license.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Purpose and history

Founded on 2026-11-15, by Jon's decisions in a mudsong interview of that day (`PURP-1`):

- **Purpose class:** necessary support. The benefit that justifies it is cheaper constitution reads in every repository that adopts the constitution.
- **Displaces:** about three sessions of mudsong's work while the first revision here is drafted. `arkham-unfolded` and `netrunner-unfolded` continue beside it.
- **Expansion:** none planned. Each later amendment comes as its own issue.
- **Visibility:** public, by Jon's decision of 2026-12-02 ([#17](https://github.com/joeloverbeck/principles-for-repos/issues/17)). It was private until then because its issues cite private repositories. Jon accepted that the names of those repositories stay visible in the issues, pull requests and history from that period; their contents remain private.
