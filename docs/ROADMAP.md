# Humanifest evolution roadmap

This is a proposal backlog, not an implemented feature list. Keep a small open
format and consumer adapters; do not turn identity into an execution platform.
Priorities reflect privacy and compatibility dependencies before feature breadth.

## P0 — Stable conformance and release contract

**Problem:** Historical drafts lacked a schema and made contradictory promises.
Shape validation cannot certify compatibility with every future release. Current
contact exports are useful projections, not lossless interchange; vCard needs
more thorough escaping, line-folding and independent consumer conformance tests.

**Proposal:** Publish immutable schema snapshots, a language-neutral positive and
negative fixture suite, explicit version support policy, and an export capability
matrix. Test imported contacts with independent consumers before advertising full
vCard compliance. Preserve legacy fixtures during a documented deprecation period.
Complete the existing abbreviated CC0 text and ship full dual-license texts
without changing license grants, after maintainer review.

**Compatibility:** Preserve current drafts; clearly distinguish unsupported future
semantics from a structurally valid document. Any stricter validation or revised
export contract needs release notes. Schema IDs become stable only on publication.
**Complexity:** Small to medium. **Benefit:** Other implementations can interoperate
without depending on Rust or guessing prose. **Alternative:** Freeze the current
draft forever; simpler today but leaves future compatibility undefined.

## P1 — Explicit disclosure projections

**Problem:** Private information can appear anywhere. Excluding api_keys is not
selective disclosure, and expanding existing exports could unexpectedly leak data.

**Proposal:** Design positive field allowlists per consumer/purpose, preview the
exact output, and require explicit selection of a disclosure profile. Keep the
full owner document local. Unknown fields should be excluded from export unless
explicitly selected. Define whether export policies travel with data or stay local.

**Compatibility:** Existing export projections remain stable. Full-document JSON
and new filtered exports need distinct modes, never silently broader defaults.
**Complexity:** Medium; nested arrays and extension paths require care.
**Benefit:** Useful to both agents and ordinary software without excess disclosure.
**Alternatives:** Hand-maintained public copies (supported now, duplication risk),
or denylist redaction (misses future/private fields). Do not promise anonymization.

## P1 — Deterministic local composition

**Problem:** Independent work/personal/creative profiles duplicate common values.

**Proposal:** First specify local relative imports, explicit ordered precedence,
cycle detection, path boundaries, bounded depth and inspectable resolved output.
Tables can merge by key; arrays should replace by default rather than invent
identity-specific merging. Define explicit deletion semantics before implementation.
Provenance must identify the source of each resolved declaration. Private modules
must never be implicitly included in public projections. No remote imports in v1.

**Compatibility:** Opt-in schema revision; old standalone files resolve unchanged.
Older consumers cannot safely ignore imports, so composed sources need a distinct
supported version and must be resolved before delivery to legacy consumers.
**Complexity:** Medium to high. **Benefit:** Reuse with predictable contexts.
**Alternatives:** Copy profiles (current behavior), Nix-generated TOML (powerful but
not portable), or unrestricted expressions (too much execution/security surface).

## P2 — Declaration provenance, uncertainty and evolution

**Problem:** Existing scalars do not encode who asserted something, when, how
certain it is or whether it is an aspiration. A learning interest is not expertise.

**Proposal:** Experiment with optional assertion metadata: declared/observed/
aspirational/inferred kind, subject approval, source, timestamp, confidence and
supersession. Prefer metadata separate from ordinary scalar values until consumers
have demonstrated a need. User corrections take precedence; suggestions require
approval, and withdrawn declarations must stop appearing in exports. Use Git for
local revision history now; do not embed a complete behavioral surveillance log.

**Compatibility:** Preserve simple fields; do not silently reinterpret existing
values as observations or verified facts. Version schemas separately from document
revision timestamps. Migration must preserve authorship and uncertainty.
**Complexity:** High semantics, medium tooling. **Benefit:** Honest representation
of changing preferences, skills and interests without treating people as static.
**Alternatives:** Wrap every scalar immediately (breaks ergonomics), or rely on Git
alone (history but no per-assertion meaning).

## P2 — Human-centered vocabulary, accessibility and authorization

**Problem:** Current communication, preferences, domains and boundaries cover useful
parts of identity, but engineering dominates examples and many ideas are free text.

**Proposal:** Collect real non-engineering examples. Pilot small optional vocabulary
for collaboration cadence, reasoning/explanation preferences, learning objectives,
interests and accessibility/interface needs. Keep values, constraints and desired
methodology distinct from measured ability. Sensitive accessibility data must be
explicitly disclosed; never diagnose or infer it. Model agent delegation as desired
policy, with enforcement in the consumer and explicit scoped authorization outside
the identity document.

**Compatibility:** Optional fields initially, stable meanings before standardization.
Do not claim custom extensions are recognized by existing exports.
**Complexity:** Medium specification work. **Benefit:** Broader utility beyond AI
and programming. **Alternatives:** Keep everything free text (portable, less machine
utility); adopt a universal personality taxonomy (overreaches and implies certainty).

## P2 — Encryption and secret-store boundaries

**Problem:** Historical api_keys mixes credentials with identity; automated
decryption risks widening access and leaking plaintext to exports or logs.

**Proposal:** Deprecate inline credentials without removing compatibility. Establish
a threat model and explicit secret references, then optional external decryption
adapters with user consent, protected storage and no implicit export. Prefer proven
external encryption tools; do not invent encryption or key management.

**Compatibility:** Legacy fields stay readable/redacted. Unsupported ciphertext
continues to fail clearly. Secret reference resolution must not be implicit.
**Complexity:** Medium to high. **Benefit:** Sovereignty without silently expanding
consumer access. **Alternatives:** No encrypted support (current, safest baseline),
or built-in cryptography (unnecessary maintenance and dependency burden).

## P3 — More interoperability, driven by consumers

**Problem:** Current integration is export-only. No MCP resources, importers,
development-environment generator or personal knowledge interface exists.

**Proposal:** Build a read-only, consent-scoped MCP resource adapter only when a
consumer needs it. Improve contact interchange with explicit loss reports and
review-before-import; names/contact data are not preferences. Provide examples of
development environment and personal knowledge consumers using the schema, without
executing tooling commands from declarations. Adaptive interfaces should consume
explicit accessibility/interaction preferences, not inferred personality scores.

**Compatibility:** Separate adapters from the core; never write imported information
over user declarations automatically. AGENTS remains one adapter among several.
**Complexity:** Medium per adapter. **Benefit:** Practical portability across open
ecosystems. **Alternatives:** Provider-specific prompt templates (narrow reach),
or implementing every listed integration now (unvalidated cost).

## P4 — Collective manifests, after individual semantics stabilize

**Problem:** Teams and communities have governance and shared commitments, not a
single person's identity. The current person structure cannot represent them honestly.

**Proposal:** Explore a separate collective schema with explicit subject kind,
governance, membership authority, shared expertise and collaboration expectations.
Reuse only neutral structures with established meaning. Keep individual consent
and private member information outside shared documents. Current module boundaries
can accommodate another model and adapters without changing individual files.

**Compatibility:** Never reinterpret person as an organization or merge members'
private manifests. A distinct schema/version must be recognized by consumers.
**Complexity:** High specification/governance work. **Benefit:** Potential community
utility without weakening individual ownership. **Alternative:** Generic subject
polymorphism now; rejected as premature abstraction.

## Launch sequencing

Finish local conformance and review first. humanifest.dev was registered through
`~/dev/namecom-cli` after explicit approval; see LAUNCH.md. The GitHub repository has also been renamed to `ducks/humanifest`.
Package availability checks/publication, tags, pushes and website deployment are
separate approved actions. Owning a domain does not automatically host the schema
or authorize disclosure of anyone's manifest.
