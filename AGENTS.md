# Weksa Instructions

Weksa follows the global coherence rule: map first, cut cleanly, build only the
parts whose authority is clear.

Before substantial implementation, state:

- Objective
- Current mechanism
- Invariants
- Intended change
- Cut line

## Project Doctrine

- Do not translate English directly into alien words.
- Decompose source text into meaning first.
- Let the alien ontology decide which distinctions split, collapse, or become
  obligatory.
- Keep neural models as semantic decomposition, generation, and critique tools.
- Keep linguistic authority in explicit tables, typed state, and deterministic
  renderers.
- Do not build rules-based language cops for fuzzy meaning. Use model-based
  classification or trainable readers for semantic interpretation; reserve
  hand-written rules for deterministic grammar and validation.

## Ownership

- Ontology owns concept identity, relations, domains, salience, and worldview
  distortions.
- Grammar owns required expression, syntax, inflection, agreement, and clause
  structure.
- Phonology owns legal sounds, syllable shape, prosody, phonotactics, and sound
  symbolism constraints.
- Morphology owns derivation, inflection, compounding, and root-family behavior.
- Diachrony owns historical sound change, semantic drift, register split, loan
  strata, and irregularity.
- Renderer owns surface forms from already-structured meaning.
- Persistent state owns maps, accepted design, invariants, evidence, scratch,
  and durable decisions.

## Persistent State

Canonical campaign, body-map, and decision state lives in Weksa's Huginn mind:

- `EUREKA_INSTANCE=weksa`, `HUGINN_ENDPOINT=rudp://10.77.0.1:17877`
- `weksa-body` (Body map and substrate ownership) and `weksa-lowering` (campaign
  state, rulings, and active decisions)
- `crates/weksa` owns executable typed state (CultCache stores for packets,
  inventory, corpus, entities, ontology, speaker state, and golf-loop runs).
- `schemas/` holds published CultNet schemas generated from `crates/weksa`.
- `state/map.yaml` is a non-canonical pointer to Huginn and `crates/weksa`.

Project truth does not belong in agent personality memory. Role dossiers or
heartbeat scheduling remain separate from language-project truth.

## Building And Verifying

- `crates/weksa` depends on CultLib's `cultcache-rs` as a git dependency pinned by
  `rev`, fetched from GitHub. With the default `CARGO_HOME` that fetch fails on a
  Mind's host. Use the pre-fetched home:
  `CARGO_HOME=/var/lib/mind-weksa-self/cargo-home cargo test --workspace`.
- `weksa packet proof <store>` admits the nibu proof packet under the key
  `packet:6e6962752d303031` (hex of `nibu-001`), not `nibu-proof-001`. Use that key
  with `weksa pronounce <store> <key>`.
