# Target: agents speak interlingua, Weksa lowers it

Campaign `weksa-lowering` (Eureka mind). Operator, 2026-10-29: "having agents
writing interlingua and using weksa to lower it to the display language would
be a fantastic feature. That would be a nice campaign to revive her with so she
doesn't come back to a dead body". And: "The goal of weksa is for interlingua to
be able to express all the nuance and subtlety a persona might want, and to
project it into both existing languages and conlangs. We can use English as the
obvious first target, create a corpus of expressive English outputs, and golf
the metrics down on a loop where we try to express the target in interlingua
and lower it to see how close we can get, improving the spec and lowering".

## Method

A corpus of expressive English persona outputs is the target. Each loop
iteration expresses a corpus item as a packet, lowers it to English, scores the
distance to the item, and improves the packet spec or the lowering where the
loss is. English is the first target; other languages and conlangs follow on
the same packets. The existing Metame golf harness
(`scripts/run-metame-persona-golf.mjs`) is the precedent, not the design: its
ground truth is Discord text, which can never feed this loop
(`gamecult-chat:ruling:discord-taints-training`).

## Why

An agent's outward speech today is English text the model chose, so meaning,
register and voice are fused in one string nobody can inspect or re-target.
Weksa's design already separates them: the packet owns meaning, speaker and scene state own address and politeness
(the language ontology holds only per-language lexicon, grammar and discourse choices), the lowerer owns
surface text and a trace. The campaign makes that design real for a live
reader, and gives Weksa's Persona a working body when her mind
(`eureka-body:follow_up:weksa-mind`) wakes.

## Live substrate (reconciled 2026-12-28; 2026-10-29 opening baseline in `docs/research/2026-10-29-weksa-substrate-facts.md`)

- The interlingua has typed Rust structures, 11 published JSON Schemas in
  `schemas/cultnet/` (including `weksa.interlingua_packet.schema.json`,
  `weksa.ontology_entry.schema.json`, `weksa.scene.schema.json`, and
  `weksa.speaker.schema.json`), CultCache stores under `data/`, and a live
  validator and CLI in `crates/weksa` (`weksa validate`, `corpus`, `inventory`,
  `entity`, `ontology`, `scene`, `speaker`, `packet`, `pronounce`, `score`,
  `split`, `loop`, `schema`).
- Prompt-driven staged-distill lowering (`weksa loop open|round|cycle`) and
  scoring (`weksa score`: chrF, meaning cosine, leak diagnostics) are live in
  `crates/weksa` alongside `data/ontology/ontology.cc` (en-US and ja-JP). The
  earlier JS `lowerInterlinguaToSpeechText` stub left `main` when the Node
  daemon was parked; deterministic Grammatical Framework rendering
  (`weksa-lowering:ruling:deterministic-conlang-pivot`, `gf-adopted`) is the
  ruled target renderer.
- No Node daemon runs on `main`: the earlier Node MiMo-TTS shim is parked at
  tag `parked/weksa-node-body`. Eve surfaces remain quarantined (`55c75e3`),
  and no new Eve surface has been added.
- Weksa's live Face state is stored as `gamecult.persona_state.v0` in Huginn
  (`huginn@weksa.service`, served by `mind-face@weksa.service` on Yggdrasil;
  `huginn persona get`), superseding the legacy VoidBot `.voidbot/state/weksa.cc`
  format.

## Prior art (docs/research/2026-10-29-interlingua-lowering-prior-art.md)

- Deterministic open-domain renderers cost per-language grammar work for
  years: GF's library covers 48 languages unevenly; Abstract Wikipedia's
  symbolic renderers are only now reaching a first language Wikipedia.
- Interlinguas that shipped (KANT) had closed domains and controlled input.
- LLMs emit meaning structures poorly when asked directly (about 60 Smatch
  few-shot vs 80-86 trained); free reasoning followed by conversion to the
  structure keeps quality (Tam et al. 2024; Shin et al. 2021).
- Round-trip checks measure consistency, not accuracy, and are inflated when
  one model does both directions.

## Invariants

- `packet-owns-meaning`: what is said lives in the packet; no lowering may add
  a claim, referent or commitment the packet lacks.
- `typed-packet`: the packet is a typed CultCache document with a published
  schema and a validator that refuses malformed packets at the door.
- `lowering-traced`: every surface text carries a trace naming the packet, the
  target profile and the choices made.
- `persona-drives-register`: every surface choice that marks who is speaking
  and how (regional origin, socioeconomic status, relative status within the
  scene, affect, and how restrained the speaker is with it) is selected by the
  target language's ontology from typed speaker state that the persona and
  scene supply, never from the lowerer's defaults. Every language, conlangs
  included, carries an ontology with its own such axes; that is how alien
  languages match the expressiveness of human ones. Operator, 2026-10-29: "The
  linguistic ontology holds this data and drives it from the persona."
- `no-eve`: no new Eve surface; operator view waits on Thing 2.
- `no-surface-leak`: no score the loop reads may rise because a loop writer
  placed the scored item's text in a packet or the inventory. No packet field
  carries free text (referents cite entity ids from the entity store); only
  Train items reach whoever mints inventory; the scorer scores the whole output
  against the whole reference with no mask (ruling
  leak-owned-by-flow-and-scorer-3).
- `corpus-clean`: no corpus item comes from Discord or another source whose
  terms forbid training use.

## Opening forks (now ruled in `weksa-lowering`)

- Lowerer shape: answered by `weksa-lowering:ruling:deterministic-conlang-pivot`
  and `weksa-lowering:ruling:gf-adopted` (GF deterministic renderer; current
  prompted `weksa loop` is the calibration/staged-distill bed).
- Metric and corpus: answered by `weksa-lowering:ruling:golf-metric-automatic`
  and `weksa-lowering:ruling:corpus-cast-plus-public-domain`. See
  `huginn rulings weksa-lowering` for the full set in force.

## Not in scope

- MiMo TTS beyond keeping its command working or parking it.
- Her Persona's mind; that is `eureka-body:follow_up:weksa-mind`.
