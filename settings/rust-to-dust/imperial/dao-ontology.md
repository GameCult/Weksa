# Rust to Dust Imperial Ontology: Dao And Path-Fit

Status: **DRAFT r0.** Companion to [language-design.md](language-design.md).
Nothing here is canon until the operator rules on it.

## How To Read This

Claims carry the same tags as `language-design.md`:

- **[E]** evidence: the source says it. Sources are Meta's words in #weksa on
  2026-11-06 (the Dao placeholder, the path-fit norm-breaking examples and
  the Dao De Jing analogy), Meta's `#general` semantic frame on 2026-12-17
  (end-of-history comfort ache and the Dao of mastery from nothing), or a cited
  file under `settings/rust-to-dust/`.
- **[I]** invention: this draft proposes it; the operator can overrule it.
- **[E→I]** extension: a source seed this draft develops.

## 1. The Value System Is Path-Fit, Not Shame And Honour

[E] The empire's value system centres on one concept that human words only
loosely map. Its working label is **Dao**, a **placeholder** that Meta accepted
until a native name and sound exist (draft `[I]` root candidate: `hāra` in
[language-design.md](language-design.md), Section 5). It means living well:
roughly self-actualization. Everyone is given gifts so that they may be used;
getting better at what one does is close to divine; presenting oneself is
something everyone must do.

[E: #general, 2026-12-17] At the end of history, unbroken privilege and unmarked
comfort create an **ache** rather than a boast: pampered stillness deprives
citizens of the real friction that sharpens a gift. That is why the empire
glorifies heroes who build mastery **from nothing** (draft `[I]` roots `tāl`
and `kēn` in [language-design.md](language-design.md)) and watches human arenas
as a living spectacle of the Dao.

[E→I] What follows, and what this ontology therefore does *not* use:

- **No audience sanction.** The measure is not what others may think (shame,
  face, honour as reputation). It is whether the act is true to the actor's own
  Dao. A speaker with no audience is still measurable against it.
- **No inner-state guilt.** Failing the Dao is *waste of a gift*, not a feeling.
  Stance grades named after human shame, pride or honour are placeholders for
  readings this ontology has not defined (see section 5).
- **Duty, not display.** Painting is not vanity; it is the duty of
  presenting oneself, a part of using the gift [E].

This replaces the shame/honour framing that earlier drafts leaned on
(`language-design.md` section 1, "shameless"; section 4, the *unpainted* split;
and `aliens.md`, "profound shamelessness"). The source file `aliens.md` is the
setting owner's and is not edited here; the tension is listed in section 6.

## 2. The Path-Fit Test

[E] Going unpainted is heresy by default (it is not being one's best self),
**unless** it expresses the speaker's own path. Examples from Meta:

- A warrior who goes into battle unpainted to show martial purity: valid.
- Breaking a norm (unpainted, obscenity) is valid when it emphasises the point
  or expresses the speaker's own path.
- A celebrity doing it as a statement: reads as **gauche**, not brave.

[I] So the ontology needs a test, not a flat rule. A norm-breaking act is read
by **fit between the act and the actor's path**:

| Input (all typed facts) | Slot it comes from |
|---|---|
| the norm broken (decoration absent, obscenity, ...) | packet predication (including seed `evidentiality` on `Slot::Predication`, `inventory.rs:459`), referent feature (`rtd.decoration_state` on `Slot::Referent`, `language-design.md` Section 6 *Packet needs*), or packet `extensions` (`Family::Extension`, no `Slot`) — carried in `Prompt::lower`'s `packet:` JSON (`Meaning`), never matched by `ontology::select` |
| the actor's **path**: field and what the actor's gift and practice are | `Speaker` slot (`weksa.speaker` in `SpeakerStateStore`). `LoweringInput::with_speaker`, `ontology::select`, and `weksa speaker put\|dump` (`3d5b6a4`) load **the utterer/commentator's** (`item.speaker`'s) document only; reading a **third-party actor referent's** `weksa.speaker` document (distinct from the commentator, per item 2 below) is not in `LoweringInput` today and belongs to the ruled GF planner (`weksa-lowering:follow_up:gf-planner-actor-speaker-state`); `rtd-imperial` value inventory remains open |
| whether the act **serves the actor's own point** (the aim it emphasises) | not a packet fact; read by the ontology from the act and the path, never put in by the client |
| scene: who watches, and whether the act is staged *for* them | `Scene` slot (`LoweringInput::with_scene` landed on `main`; `rtd-imperial` value inventory remains open) |

The output is a **reading**, chosen by the ontology, never sent in a packet:

| Reading | When [I] |
|---|---|
| **devout** | the norm is kept, the gift is shown |
| **heretical** | the norm is broken and nothing in the actor's path calls for it |
| **path-true** | the norm is broken and the act expresses the actor's own path (the warrior) |
| **gauche** | the norm is broken as a statement the path does not carry; the act borrows the *look* of path-true without the path (the celebrity) |

[I] Two properties keep this from becoming a status detector:

1. *Gauche* is a fit failure, not a rank. A high-standing actor can be gauche in
   one act and path-true in another.
2. The test is judged against the **actor's** path, not the speaker's. The
   commentator infers it from conduct and marks the inference as inferred
   (`evidentiality`, `language-design.md` section 3, category 5), because the
   performer's sincerity is not telemetry.

[I] Open: whether the same test governs obscenity and other norm-breaking, or
only the unpainted case. Meta named both as examples [E]; the shared test is
this draft's generalisation.

## 3. Native Terms: Context-Tagged Readings, Chosen Gloss Recorded Apart

[E, Meta's Dao De Jing analogy] A native term is not one English equivalent.
Model it as a term with **several readings, each tagged with the context that
selects it**, and record the **gloss chosen for a given lowering separately**,
so the choice can be audited and changed without rewriting the term.

Two records, held apart [I]:

**Term** (the imperial ontology's own, language-side):

- `term`: a native id. Until a name exists it is an opaque placeholder; `Dao`
  is the placeholder label for the first term, and is not a spelling.
- `readings`: each is `{ context, sense }`, where `context` is a typed
  condition over feature values (speaker path, scene, stance, packet facts) and
  `sense` is a short description of the meaning in that context. No reading
  names an English word as its meaning.
- Selection among readings is deterministic from `context`; if none matches the
  term is left unlowered, not defaulted.

**Gloss choice** (per lowering, target-side):

- `{ term, reading, target_language, chosen_gloss, why }`.
- It lives with the lowering that made it, not in the term. Two lowerings of one
  term into the same language may choose different glosses, and the term does
  not change.

First term, all readings [I] unless tagged:

| Term | Reading context | Sense |
|---|---|---|
| `Dao` (placeholder) | general | living well: the full use of one's given gifts; self-actualization [E] |
| `Dao` | the actor's practice improving | getting better at one's work as near-divine [E] |
| `Dao` | presenting oneself | the duty of presenting oneself, painted or path-true bare [E→I] |
| `Dao` | norm broken, path-fit | the actor's own path, as grounds for an exception [E→I] |

| Gloss choices (illustration only) | |
|---|---|
| `Dao`, general, en-US | "the way", chosen for a reader who knows the analogy; recorded as a choice, not as the meaning [I] |

[E→I] Why: the analogy Meta drew is the Dao De Jing's many human
translations, each choosing a gloss for one native term. Recording the choice
beside, not inside, the term is what lets the
[Dao De Jing test bed](../../../docs/targets/dao-de-jing-test-bed.md) (live on
`main` with `data/daodejing/`, though multi-reading term modelling itself is
still untested there) compare lowerings of one term.

[I] Beyond `Dao`/`hāra`, the same context-tagged split already applies to six
other foundational seeds owned in [language-design.md](language-design.md) §5
(no full lexicon copy kept here): `tāl` (unshaken stillness vs. end-of-history
comfort ache), `kāl` (chosen constraint vs. enforced handicap duel in
[broadcast #13a](broadcast-corpus-slice-draft.md)), `nūl` (bare `high = ∅`
split by timbre into *path-true bare*, *heretical*, or *gauche*), `mēla`
(public spectacle staged for an audience vs. notoriety easily folded back into
imperial media; lowered without contempt in [pub #E1](panel-and-pub-corpus-slice-draft.md)
via the compound `tāl-mēla`), `rūn` (unperformed living practice vs. what
imperial media misreads as noise), and `tūru` (unfolded/single-tract speaker,
client species, or human contender — read respectfully with `kēn`/`sīra` or
patronizingly with `mēla`).

**Worked gloss-choice split (from current draft slices, `[I]`):** until
`data/daodejing/` adds an item containing *Dao* (see `docs/targets/dao-de-jing-test-bed.md`,
"What the scorer cannot see"), these three pairs show how one term keeps distinct
`chosen_gloss` rows without collapsing its native readings:

| Term | Reading context (source line) | `en-US` `chosen_gloss` | Why it is a choice, not the meaning |
|---|---|---|---|
| `kāl` | bare stem on `H` for voluntary handicap ([broadcast #3](broadcast-corpus-slice-draft.md)) | "chosen constraint" | Pairs constraint with `kēn` (earnest friction); compound echo on `L` in `#13a`: `kāl-kēn` ("constrained-duel"). |
| `kāl` | bare stem on `H` for ring boundary or imposed sanction ([broadcast #4](broadcast-corpus-slice-draft.md); [#13a](broadcast-corpus-slice-draft.md)) | "rule/boundary" (#4) / "enforced constraint" (#13a) | Same stem for imposed limit rather than voluntary craft; compound echo on `L` in `#13a`: `lāʃa-kāl` ("decreed-limit"). |
| `mēla` | human guest's refusal/rant folded into studio broadcast ([panel #P3](panel-and-pub-corpus-slice-draft.md)) | "spectacle" | Lexical stem carries staged-audience framing only; the mixed `3:2` ↔ off-`2:1` ache sits on `Δ` (unset in `ontology-draft.md` r5 pending §5), not inside `mēla`. |
| `mēla` | bare stem on `L` turned down without judgment ([pub #E1](panel-and-pub-corpus-slice-draft.md)) | "the TV broadcast" | Zero contempt toward `mēla`, making room for `rūn`; compound echo in `#E1` (A1): `tāl-mēla` ("still-spectacle"). |
| `tūru` | guest introduced live ([panel #P1](panel-and-pub-corpus-slice-draft.md)) | "single-tract guest" | Names speaker morphology (`tūru` vs. twin-syrinx Talseri), not outsider rank. |
| `tūru` | outmatched duel target ([broadcast #13a](broadcast-corpus-slice-draft.md)) | "human contender" (HTR gloss: "single-tract", vs. `kāl sēn`) | Same morphology contrast, tilted by arena framing against an imperial sanction. |

## 4. What This Gives The Lowerer (Selector And Reader Contract)

[I] Nothing new in the packet (`rtd-imperial-aesthetic-reading-to-ontology`): the packet carries neutral facts plus `stance`, never *devout*, *heretical*, *path-true*, or *gauche*. This keeps the lowerer from English-to-alien substitution: no English word is a key.

**Selector boundary (mapped 2026-12-30, `weksa-lowering:follow_up:esc-1798589536068-3527`):** `ontology::select` (`crates/weksa/src/ontology.rs:173-179`), `check_ontology_entry` (`crates/weksa/src/store.rs:1225-1232`), and `condition_slot` (`crates/weksa/src/context.rs:426-432`) stay strictly scoped to the four utterance-level singleton slots (`Stance | Discourse | Scene | Speaker`) and are **not** widened to graph-level slots or multi-entity lookups. Each of those four slots has cardinality 0..1 per `LoweringInput`, so flat `Condition { slot, feature, test }` is unambiguous; `Slot::Predication` and `Slot::Referent` sit on 0..64 packet nodes (`Packet::MAX_NODES`) and `Family::Extension` has no `Slot` at all, so flat conditions cannot bind an actor referent to a norm-breaking predication in multi-party packets. Adding a graph-query DSL onto the prompted-bed selector would add liability to plumbing that `weksa-lowering:ruling:deterministic-conlang-pivot` and `gf-adopted` already plan to retire before `conlang-start-answer` unlocks `rtd-imperial` Rust work.

Path-fit therefore splits cleanly by layer:

- **Current prompted bed (`crates/weksa` `main`):** `rtd-imperial` `OntologyEntry` rows admitted through `OntologyStore::admit` condition only on `Stance | Discourse | Scene | Speaker` (or `when: []`), so no minted entry is rejected at admission. Node-level packet facts (`Slot::Predication` `evidentiality`, `Slot::Referent` `rtd.decoration_state`, and packet `extensions`) already reach the model verbatim in `Prompt::lower`'s `packet:` JSON (`Meaning`, `crates/weksa/src/context.rs:485-493, 657-665`). First-person utterances (actor == `item.speaker`) have the actor's `Speaker` axes via `LoweringInput::with_speaker`; third-party commentary (§2 item 2) does not hydrate referent entities' `weksa.speaker` documents in `LoweringInput`.
- **Ruled deterministic GF renderer (`weksa-lowering/gf-target:docs/targets/weksa-render.md`, `gf-adopted`):** Full third-party path-fit belongs to the graph-aware Rust planner, which joins the norm-breaking predication (`evidentiality`) → its actor referent (`rtd.decoration_state`, `EntityId`) → **that actor entity's** `weksa.speaker` document from `SpeakerStateStore` (distinct from `item.speaker`, tracked by `weksa-lowering:follow_up:gf-planner-actor-speaker-state`) plus `Scene` and `Stance`, emitting the path-fit choice as an abstract-tree node (`abstract-level-choices`).
- **What this gives up:** The prompted bed cannot gate an `OntologyStore` row on a per-referent/per-predication feature or a third-party actor's `weksa.speaker` document.

## 5. Placeholders

[I] These stance-adjacent names are **placeholders** for readings this ontology
has not defined, and must not be read as human shame/honour:

- `shame` (seed stance feature): in the inventory today as a felt-affect grade.
  Whether the empire has a felt affect of this shape, or only the *waste of a
  gift* reading above, is open.
- `contempt` and `affection` in the example stance (`panel` pairing, section 3
  of `language-design.md`): human labels for a pairing whose imperial
  reading is unsettled.
- "honor" and "vulgar" as used in the existing spec: placeholders for
  path-fit success and failure.

## 6. Open

- Standalone confirmation of the native name for Dao (`hāra` `[I]` currently
  appears inside the approved autonym **Senhara** `[E: rtd-imperial-culture-name-senhara]`
  and language name **Senhara sūri** `[E: rtd-imperial-language-name-senhara-suri]`)
  and the native physical sound of Dao.
- Whether the unpainted exception reads as sincere or suspect to the commentator
  is the question Meta was asked; the answer so far is *path-true* is sincere
  and *gauche* is not [E→I], but how a commentator tells them apart from
  conduct alone is open.
- `aliens.md` says unpainted is "profound shamelessness" and a rare few go
  unpainted "as a controversial artistic claim": the first is the baseline
  reading this draft re-frames as heresy against Dao; the second is close to
  *path-true*. The setting owner should rule on whether to reword the source.
- Whether *devout/heretical/path-true/gauche* are the right four, or a
  continuous fit grade.
