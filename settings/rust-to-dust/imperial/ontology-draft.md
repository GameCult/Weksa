# Senhara sūri (`rtd-imperial`) Ontology Seed Draft (r0)

Status: **Draft for review (not yet admitted to `data/ontology/ontology.cc`).**
Live `rtd-imperial` store admission and Rust work remain gated on
`conlang-start-answer`; this document stages the first 10 target-projection
entries against the live `data/interlingua/inventory.cc` feature table (rev 3)
and the 2026-12-30 `#weksa` rulings (`$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`).

## Selector Boundary

Per [dao-ontology.md](dao-ontology.md) Section 4 (`ontology::select`,
`crates/weksa/src/ontology.rs:173-179`):

- Every `when:` condition below uses **only** the four utterance-level
  singleton slots (`Stance | Discourse | Scene | Speaker`) or `when: []`.
- Every `feature:<n>` below is an existing ID from `data/interlingua/inventory.cc`
  (no invented features, no node-level `Predication` or `Referent` selectors).
- Node-level packet facts (`feature:5` `evidentiality`, `rtd.decoration_state`,
  packet `extensions`) are read by the model directly from packet JSON and
  referenced only inside rule prose.
- Third-party actor path-fit (joining a predication, an actor referent, and that
  actor's own `weksa.speaker` state) belongs to the GF planner, not flat
  `ontology::select` rules.
- Specific acoustic ratio and timbre values remain `[I]` until auditioned in
  AquaSynth.

## Live `inventory.cc` Feature IDs Used Below

| ID | Slot | Name | Type |
|---|---|---|---|
| `feature:7` | `Discourse` | `certainty` | `Grade` (`0..1000`) |
| `feature:9` | `Stance` | `anger` | `Grade` (`0..1000`) |
| `feature:11` | `Stance` | `sadness` | `Grade` (`0..1000`) |
| `feature:12` | `Stance` | `joy` | `Grade` (`0..1000`) |
| `feature:15` | `Stance` | `contempt` | `Grade` (`0..1000`) |
| `feature:16` | `Stance` | `affection` | `Grade` (`0..1000`) |
| `feature:18` | `Stance` | `restraint` | `Grade` (`0..1000`) |
| `feature:19` | `Scene` | `relative_status` | `Option("below" \| "level" \| "above")` |
| `feature:20` | `Scene` | `intimacy` | `Grade` (`0..1000`) |
| `feature:21` | `Scene` | `in_group` | `Flag` (`bool`) |

*(Node-level `feature:5` `evidentiality` is `[Predication]` and appears only in
rule prose below, never in `when:`.)*

---

## Draft Seed Entries (10)

### `onto:rtd-imperial:1` (`grammar`)
- **when:** `[]`
- **Rule:** Preserve the ruled multichannel split (Meta `#weksa`
  `$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`): carry core predication and
  concrete anchors on the **low voice (`L`)**, standing/field/path-fit
  modifiers on the **high voice (`H`)**, stance and path-fit appraisal on the
  **interval (`Δ = f_high / f_low`)**, and breath-unit framing on shared
  aperture. Never omit `H` by silence; mark deliberate absence as explicit zero
  (`∅`, `opening = 0`).
- **Channel hint (`[I]`):** Unmarked baseline holds `(L, H, Δ=2:1, aperture=open)`.

### `onto:rtd-imperial:2` (`discourse`)
- **when:** `[]`
- **Rule:** Keep the speech act intact. Read node-level `evidentiality`
  (`feature:5` in packet JSON, never in `when:`) onto `L` gate crispness and
  resonance: `direct` takes crisp steady onset; `inferred` takes clean tone
  paired with an explicit witness/inference qualifier (`lāʃa` / `kēn`) so
  inferred sincerity is never presented as hard telemetry; `reported` and
  `assumed` soften into breathy low-Q wash.

### `onto:rtd-imperial:3` (`grammar`)
- **when:** `[Stance feature:18 (restraint) >= 600]`
- **Rule:** **Inverted restraint.** Under high restraint, actively compensate
  tension so `Δ` stays locked pure (`2:1`, or steady high-Q `~15:8` when longing
  is present). Do not flatten affect into English-style understatement; the
  effort of holding pitch lock clean under strong drive *is* the display of
  discipline.

### `onto:rtd-imperial:4` (`lexicon`)
- **when:** `[Stance feature:9 (anger) >= 600, Stance feature:18 (restraint) <= 300]`
- **Rule:** **Uncompensated drive (`xūs`).** Anger with low restraint spills
  raw pressure into FM `load_detune`, beat roughness, and soft-clipping smear.
  Target register reads this as vulgarity or gauche collapse rather than
  righteous bluntness; pair with `xūs` only when depicting loss of form or
  overmatch.

### `onto:rtd-imperial:5` (`lexicon`)
- **when:** `[Stance feature:16 (affection) >= 600, Stance feature:18 (restraint) >= 500]`
- **Rule:** **Earnest friction & respect.** Warm appraisal leans `Δ` down onto
  grounded consonance (`3:2` fifth or `4:3` fourth), pairing sincere grit
  (`sīra` / `kēn`) with a steady `L` anchor rather than soft hedging or pet
  names.

### `onto:rtd-imperial:6` (`lexicon`)
- **when:** `[Stance feature:11 (sadness) >= 600, Stance feature:18 (restraint) >= 600]`
- **Rule:** **The comfort ache (`tāl`).** Restrained sorrow or longing settles
  both voices motionless at high Q with zero aperture sweep, `Δ` sitting a
  razor-thin slow beat off `2:1` (`~15:8` or `17:8`) without FM roughness.
  Expresses stillness hollowing out the Way rather than noisy grief.

### `onto:rtd-imperial:7` (`lexicon`)
- **when:** `[Stance feature:15 (contempt) >= 600, Stance feature:18 (restraint) >= 600]`
- **Rule:** **Cool boundary correction.** Deliberately hold zero heat: dry
  `2:1` octave lock paired with a crisp `kāl` cutoff on `L`. Frame the breach as
  absent finish (`sēn`) or crossed constraint (`kāl`) rather than personal
  insult.

### `onto:rtd-imperial:8` (`discourse`)
- **when:** `[Discourse feature:7 (certainty) >= 800]`
- **Rule:** **Witnessed verdict (`lāʃa`).** Hold simultaneous dual-voice chime
  pure on `2:1` long enough to measure (or lift to `9:4`–`5:2` when packet
  facts warrant awe through clean constraint), with wide smooth shared aperture
  framing the utterance as a formal gallery verdict.

### `onto:rtd-imperial:9` (`discourse`)
- **when:** `[Scene feature:21 (in_group) == true, Scene feature:20 (intimacy) >= 650]`
- **Rule:** **Unperformed living practice (`rūn`).** Narrow muted shared
  aperture, warm low-pressure `L`, and optional explicit `high = ∅`. Keeps
  ordinary in-group speech structurally distinct from wide-aperture public
  spectacle (`mēla`).

### `onto:rtd-imperial:10` (`discourse`)
- **when:** `[Scene feature:21 (in_group) == false, Scene feature:19 (relative_status) == "above"]`
- **Rule:** **Client-species / single-tract adapter register (`tūru`).** When
  addressing out-group speakers of lower standing across the cosmopolitan
  empire (cf. Meta `#weksa` 2026-12-30T02:00:56Z
  `$q5nYbVM5YfLtTQrr4HMzs5mh7-5XnKZbIa42YX3fRIg`: *"Worth noting that the Empire
  is ridiculously cosmopolitan, I don't think the Talseri would even be a
  majority, though the species that can and want to integrate are far fewer than
  the total number of client species."*), keep modifiers explicit and linearized
  for single-tract realization (`Senhara sūri` HTR or split-modality adapters)
  rather than relying solely on simultaneous `Δ` lock. Pair `tūru` with `kēn` /
  `sīra` when respecting sincere effort, or `mēla` when patronizing spectacle.

---

## Deliberately Omitted & Open Gaps

- **`shame` (`feature:17`):** Omitted from this draft because
  [dao-ontology.md](dao-ontology.md) Sections 1 and 5 leave open whether
  imperial `shame` denotes *waste of a gift / breach of the Way* or felt
  inner-state guilt. Do not mint a `shame` ontology rule until Meta rules on
  that boundary.
- **Unmodeled imperial affects (`longing_ache[I]`, `awe[I]`):** Used as
  placeholders in [broadcast-corpus-slice-draft.md](broadcast-corpus-slice-draft.md)
  but absent from `inventory.cc` rev 3; `onto:rtd-imperial:6` and `:8`
  approximate them with `sadness + restraint` and `certainty >= 800` until
  inventory expansion is ruled.
- **Public witness vs. private scene:** Currently approximated by `in_group` +
  `intimacy` (`onto:rtd-imperial:9`); a dedicated `Scene` axis (`staged_for_audience`
  or `broadcast_frame`) would separate formal gallery commentary from ordinary
  out-group conversation.
- **Third-party actor path-fit & `rtd.decoration_state`:** Cannot be expressed
  in flat `ontology::select` conditions; handled downstream by the GF planner.
