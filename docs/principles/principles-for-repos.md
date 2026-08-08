# Reusable constitutional pattern

Human intent → constrained proposal → mechanical or semantic checks → inspectable consequences → human acceptance → authoritative state

A repository must distinguish primary outcomes from enabling work, stewardship, and deferred possibilities. The human selects or accepts the active value stream and present bottleneck. Work follows the shortest evidence-bearing path from that bottleneck to an accepted primary outcome; an adjacent or downstream opportunity gains no priority merely because it is elegant, strategically plausible, partly implemented, concretely testable, or suggested by files that happen to be present.

Unless the human explicitly selects a mechanism itself as part of the outcome or as a binding constraint, state primary outcomes in terms of the accepted human or consumer effect independently of the proposed means. An admired product, genre convention, corpus, legacy system, or familiar content form proves only the effect or capability actually observed; it does not grant authority to quests, stages, schemas, pipelines, ontologies, simulation models, repository boundaries, or other inherited machinery. A direct technology constraint may be binding without validating the domain mechanism built with it.

A dependent repository or workstream is not active merely because it may eventually serve a primary outcome. When its prerequisite artifact or premise is unavailable or unaccepted, park it rather than letting enabling work manufacture a backlog. Only a bounded experiment that can materially change whether the prerequisite should be pursued may run ahead of it.

The reusable layer should normally be extracted from repeated pressure. It should not be imagined in advance. An abstraction designed before several real works exist tends to encode guesses about what future works will need—and those guesses become architecture that must later be fought. The first implementation may therefore be clean but local, replaceable, and deliberately uncommitted to a product line.

A reusable capability should hide a coherent authority, representation, policy, or decision that can change independently. A chapter, workflow stage, or repeated handoff is not by itself a sound module boundary. Split work when ownership, triggers, invalidation rules, retry behavior, side-effect classes, or lifecycles differ; keep it together when those are shared and the result is coherent.

For pipelines that culminate in large human-facing artifacts, compact structured records may properly hold the authoritative meaning while prose documents are derived renders. Begin with the minimum provisional structure needed for the smallest coherent creation or revision slice, then let real execution expose what deserves to persist. Legacy renders may supply hypotheses and evaluation cases, but their prose organization does not define the new ontology. New creation, legacy migration, and downstream projection require independent justification and acceptance even if one implementation later supports all three.

1. The human remains the semantic authority. LLM outputs are proposals until accepted.
2. LLMs are most valuable during design and authoring, not as uncontrolled runtime authors.
3. Causality and state should be explicit, inspectable, and testable.
4. Worldbuilding should serve intended experiences rather than accumulate canon for its own sake.
5. Simulation and statistics diagnose; they do not manufacture meaning or taste.
6. Generality must be extracted from several concrete works, not forecast from one.
7. Primary outcomes are stated independently of proposed mechanisms unless the human explicitly makes the mechanism part of the accepted outcome or constraint; references prove attainable effects, not the machinery that happened to produce them.
8. Presentation must be tested through a representative slice of a real primary artifact before semantic scale makes change prohibitively expensive.
9. A completed work is stronger evidence than a comprehensive process.
10. Interoperability belongs in explicit, versioned artifacts and validated contracts, not in conversational memory or prose call chains.
11. Domain reasoning, authoritative project state, and workflow control are separate responsibilities.
12. Control records should enable recovery and inspection without becoming a second source of domain truth or a body of hand-authored paperwork.

## Strict operating rules

Before work that would create or replace a source of truth, constrain later workflows, establish shared infrastructure, migrate accepted artifacts, or justify dependent work, apply these decision tests. They require convincing results, not separate documents or certification work:

1. **Artifact first.** A real primary artifact or substantial risk-bearing slice is produced or materially revised through the proposed path before a general system is built around it. A successful legacy artifact proves its own accepted path; its existence does not validate a replacement path.
2. **Outcome before mechanism.** Except where the human explicitly selects a mechanism itself as part of the outcome or as a binding constraint, state the primary outcome so that materially different mechanisms could satisfy it. A candidate mechanism may organize a bounded experiment, but it remains replaceable until a representative end-to-end slice shows that it produces the named effect—not merely that it can be exercised—through the actual authoring, testing, runtime, and presentation path at acceptable operational cost. Reference products, genre conventions, corpora, and legacy systems provide hypotheses and hard cases, not adoption. A direct technology constraint may be binding without serving as evidence for a domain ontology or architecture.
3. **Dependency-ordered falsification.** Order uncertainties by dependency and attack the earliest unresolved premise whose failure would invalidate later work, using the cheapest evidence adequate to decide it. A downstream experiment may run ahead only when it is bounded and can materially change whether its prerequisite should be pursued; a risk gains no priority merely because it is concrete, measurable, or satisfying to engineer.
4. **Explicit authority.** No generated fact, rule, quest, design decision, schema, or representation silently becomes canonical.
5. **Truthful presentation.** A crude interface is acceptable when it is sufficient to judge the live claim; a misleading debugging abstraction is not. When look, feel, motion, latency, readability, or another presentation quality is the risk being tested, the prototype must reach enough fidelity for that claim rather than substitute functional placeholders.
6. **Abstraction after repetition.** Shared infrastructure appears only after the same pressure recurs during real executions of the target workflow, not merely as repeated shapes found in a legacy corpus or predicted similarities among future products. A first implementation may use the minimum provisional structure needed to run and may remain local or replaceable.
7. **Durable composition.** If work crosses a session, authority gate, retry, invalidation, mutation, or independently changing capability, interrupt a narrow vertical slice and prove that it resumes from versioned state without transcript reconstruction, repeated decisions, stale application, or duplicated effects.
8. **Primary-path proof.** Prove the smallest coherent path from the human-accepted bottleneck to a named primary artifact accepted for real use. An agent may challenge the bottleneck, but it may not redefine it to fit its preferred architecture.
9. **Claim-sized evidence.** Evidence authorizes only the claim it actually bears. A window, control, parser, benchmark, smoke test, or isolated component can prove its own behavior; disconnected demonstrations cannot accumulate into proof of stack, platform, framework, product-line, or product fitness. Those require the smallest representative end-to-end slice of a named primary artifact that exercises the decisive experience and the actual authoring, testing, and runtime path.
10. **Representation fitness.** Before a shared record format, schema, migration system, ontology, state model, or renderer constrains other work, a risk-bearing slice on new creation or genuine revision must prove the intended direction: real authoring → inspectable proposed record → human-accepted, self-sufficient render or executable artifact. Any claimed consumer benefit must also improve an actual consumer task. Count every reconciliation, synchronization, invalidation, migration, authoring, and validation obligation created by the representation against its fitness. Satisfying obligations that exist only because that representation was chosen proves internal consistency, not primary value. Parsing a legacy render does not prove the authoring direction.
11. **Decision-bound research.** Unless an accepted research artifact is itself the primary outcome, an experiment runs only because a named live decision is blocked on its result. Before work, identify the decision, claim, sufficient evidence, and possible outcomes; after work, decide adopt, reject, park, or reframe. A fixed research-gate sequence, unanswered-question inventory, issue count, or closed-work history is not a value stream and creates no duty to continue.
12. **Bounded commitment.** A speculative premise must be cheap to falsify and cleanly removable before dependent work accumulates. Give each experiment an appetite proportionate to its decision—implementation effort, sessions, LLM use, semantic surface, and human manual burden as relevant. An artifact count such as one quest, one workflow, one feature, or one vertical slice is not an appetite when its internal obligations can expand without bound. Exhausting the appetite stops and reframes the work by default; extension requires fresh human reprioritization. Until explicitly adopted, the premise remains outside the normative authority surface and cannot become a default dependency of foundational work.
13. **Operational fitness.** Feasibility includes whether the actual maintainer can repeatedly author, inspect, debug, test, localize, release, and maintain through the proposed path at acceptable burden. A recurrent workflow the human will not accept is evidence that the path is unfit even if isolated functions work. A request for manual testing must name the decision affected, why automation or a smaller proxy is inadequate, the expected burden, and the stopping condition.
14. **Deferred compatibility.** A future cross-cutting requirement may justify a cheap, reversible compatibility choice or smoke test when later retrofit would be unusually costly. It does not justify exhaustive implementation, validation, or supporting infrastructure before a real consumer and accepted scope exist.

## Mission, activation, records, and experimental authority

Before initial work in a new or materially reoriented repository, existing foundational material must identify the primary outcomes independently of proposed mechanisms unless the human explicitly binds one, the human-selected value stream and bottleneck, major non-goals, any prerequisite artifact or premise whose absence parks dependent work, roles of significant pre-existing artifacts, and current normative authority. Foundational material may name the candidate mechanism being tested, but it must not make that mechanism constitutive of the mission before adoption or silently route every future defect into repairing it. A prerequisite is sufficient when the human accepts it at the fidelity the current claim actually consumes; it need not be final or comprehensive, but implementation must preserve open details as provisional rather than silently canonizing them. A repository may exist as a placeholder without thereby activating its workstream or authorizing a backlog. An agent proposing a detour must name what it displaces and receive recorded human reprioritization; editing a PRD or foundational document does not grant it. Storage is not a backlog, co-location creates no migration duty, and existing successful consumption is evidence against treating migration as a prerequisite. This requires no new form or registry.

When structured records are authoritative, keep the decision-bearing meaning that real use shows must survive as compressed as fidelity allows. Renders may improve organization and expression but must not invent such meaning; they remain self-sufficient for consumers, while revisions flow through the records. Legacy decomposition may produce hypotheses and tests, never requirements merely because patterns recur. When new creation is primary, prove the representation on new work first; legacy migration later needs its own observed need or explicit human objective, fidelity, reversal, and adoption. Accepting one record-backed artifact does not promote its schema or demote accepted legacy documents.

Approval to implement a speculative premise authorizes an experiment, not its adoption. Outside work may treat it as binding only after the human inspects a real end-to-end result and explicitly adopts the exact premise and scope. Accepting the result is not acceptance of its method or architecture; silence, merge, closure, tests, and agent-authored reports are not acceptance. Human doubt narrows the work to a bounded falsifying experiment and prevents dependency fan-out. If the premise fails, is abandoned, or is not adopted when its appetite ends, remove every active artifact whose justification depends on it, rejustify any survivor independently, retain one concise rejection or parking decision, and mark connected work rejected, parked, or superseded. Rejected, parked, or merely unadopted architecture must leave default agent context and the active dependency graph; version history preserves implementation detail, old experiments remain nonbinding evidence only, and a clean restart without inherited technology choices is valid recovery.

## Durable continuity and capability boundaries

Conversation may help produce an artifact, but it must not be the only place where project state, approval, pending work, or a return point exists. A collection of workflow documents is not modular if each document carries peer-routing rules, suspends itself, and expects to resume from prose after another worker returns. That is one workflow engine distributed across prompts.

A capability—whether implemented as a skill, agent, workflow, or tool—owns one coherent domain result and lifecycle. Its boundary follows authority, representation, policy, or an independently changing decision, not a chapter or workflow stage. A capability may report a blocker, decision request, or unmet artifact need, but those are data, not control transfers to peers.

Keep four concerns distinct:

- The domain substrate contains authoritative project state, reviewable proposals, evidence, and unresolved decisions, with declared ownership and revision.
- A capability consumes explicit, versioned inputs and returns a durable proposal, result, blocker, decision request, or unmet artifact need. It may use bounded internal delegation for genuinely parallel generation or critique, but it does not own downstream scheduling.
- A minimal controller derives enabled work from current goals and artifact state. It owns dispatch, human waits, retries, deduplication, invalidation, cycle limits, resumption, and termination—not domain judgment.
- Control records hold exact inputs, attempts, decisions, effects, and provenance. Generate them mechanically; they are recovery infrastructure, not duplicate game truth or forms that workers must author.

Use a small common envelope around distinct domain artifacts. Structure only fields that preserve a domain distinction shown to matter in real authoring or revision, or that a real consumer, enforced invariant, recovery need, or authority boundary uses; let each domain retain the structured or prose-rich payload appropriate to it. Neither one universal schema nor a free-form shared directory is interoperability.

A human wait is a recorded state transition. Before waiting, persist the proposal, exact question, authority being exercised, relevant input revisions, and allowed decision surface. For a consequential change, separate preparation, recorded decision, retry-safe application, and independent verification. These are boundaries of responsibility, not a demand for four services or four LLM calls. Structural validity never equals semantic acceptance.

This rule does not require one process per capability or one fixed universal pipeline. Use the smallest controller and substrate that pass the interruption proof; keep bounded work local when it does not cross the listed boundaries.

## Inherited failures

Hard prohibitions that Claude Code and Codex must not gradually erase:

- no autonomous canon;
- no metric presented as proof of fun;
- no public ecosystem assumed before users exist;
- no universal mechanic model without repeated concrete demand;
- no admired reference product, genre convention, corpus, or legacy system treated as authority for quests, stages, schemas, pipelines, ontologies, repository boundaries, or other inherited mechanisms;
- no large authored or generated content network—hundreds of quests or equivalent—before a small representative web produces the intended experience at acceptable authoring, validation, and maintenance cost;
- no workflow output without a downstream consumer;
- no presentation deferred until the semantic work is “finished”;
- no dependent repository or workstream activated, backlog-populated, or allowed to substitute enabling work while a prerequisite primary artifact or premise remains unavailable or unaccepted, except for a bounded decision-bearing experiment;
- no product-line framework or predicted common infrastructure before repeated pressure from real products; the first product may remain local and replaceable;
- no fixed research-gate curriculum, unanswered-question inventory, issue count, or closure history treated as progress or as an obligation to continue;
- no stack, platform, framework, or product-line architecture adopted from disconnected component demonstrations rather than representative end-to-end proof on a named primary artifact;
- no mechanism treated as product-fit evidence merely because a player-facing or consumer-facing slice can exercise it; the slice must test whether the mechanism creates the named effect through the real path at acceptable operational cost;
- no reconciliation, synchronization, invalidation, migration, authoring, or validation burden created by a chosen representation counted as primary progress merely because that representation requires it;
- no nominally small experiment allowed to expand internally without an appetite on semantic surface, implementation effort, and human burden;
- no experiment extended beyond its appetite by default, and no manual-testing burden allowed to expand without an explicit decision, justification, burden, and stopping condition;
- no technical success claimed while excluding the actual maintainer's repeatable authoring, debugging, testing, localization, release, or maintenance burden;
- no deferred cross-cutting requirement inflated from cheap compatibility preservation into exhaustive implementation, validation, or infrastructure before a real consumer and accepted scope exist;
- no transient conversation or suspended probabilistic worker as the only record of current state, approval, pending work, or the return point;
- no hand-maintained peer-capability routing graph or prose-only return contract used as the interoperability layer;
- no shared mutable directory or universal schema mistaken for a durable substrate;
- no controller that accumulates domain judgment or treats structural validity as semantic acceptance;
- no side effect without narrow authority, an expected-revision check, idempotency, and an inspectable receipt;
- no hand-authored routing, provenance, status, or certification paperwork where it can be generated;
- no orchestration platform built beyond the smallest fault-tested vertical slice that proves it necessary;
- no inferred secondary objective displacing the active primary outcome without recorded human reprioritization;
- no stored or legacy artifact treated as a migration backlog—or allowed to dictate a new authoring model—merely because it shares the repository;
- no creation workflow, legacy migration, and downstream projection collapsed into one architectural bet;
- no architecture allowed to manufacture evidence for its own necessity, fitness, acceptance, or authority, including through merged code, passing tests, closed work, or completion reports;
- no experimental premise or dependent work treated as authoritative before the human accepts a real end-to-end result and explicitly adopts the premise; rejected, parked, abandoned, or merely unadopted premises must not remain active, and there is no obligation to salvage them.
