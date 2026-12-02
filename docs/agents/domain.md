# Domain docs

How the engineering skills consume this repository's domain documentation when exploring it.

## Before exploring, read these

- **`## Normative definitions`** in `docs/principles/principles-for-repos.md`: the authoritative vocabulary. Only an accepted revision changes it.
- **`GLOSSARY.md`** at the repository root, if it exists. It holds terms for the tooling (`src/`, `tests/`) and links to a normative definition wherever one applies. A term that would restate, narrow or redefine a normative one is a constitution amendment: propose it under `ADOPT-4`.
- **`docs/adr/`**, if it exists: read the ADRs that touch the area you're about to work in.

If a file doesn't exist, **proceed silently**. `/domain-modeling` creates `GLOSSARY.md` and ADRs lazily, when a term or decision actually gets resolved inside an accepted issue; the core forbids a speculative ADR family (`GOV-1`).

## Where decisions live

The constitution's decisions are its accepted revisions, each a tagged commit, with their issues and pull requests. An ADR records only a tooling decision no revision or issue already holds; it never stands in for a revision or for Jon's acceptance.

## File structure

```
/
├── docs/principles/principles-for-repos.md   ← Normative definitions
├── GLOSSARY.md                               ← tooling terms, created lazily
├── docs/adr/                                 ← tooling decisions, created lazily
└── src/
```

## Use the vocabulary

When your output names a domain concept (in an issue title, a refactor proposal, a hypothesis, a test name), use the term as the Normative definitions or `GLOSSARY.md` define it. Keep to the defined term rather than a synonym.

If the concept you need isn't defined yet, that's a signal: either you're inventing language the project doesn't use (reconsider) or there's a real gap (note it for `/domain-modeling`, or for an amendment when the term is normative).

## Flag conflicts

If your output contradicts an existing ADR, or a normative rule or definition, surface it explicitly by its ID rather than silently overriding:

> _Contradicts ADR-0007 (event-sourced orders), but worth reopening because…_
