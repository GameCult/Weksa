# Senhara sūri (`rtd-imperial`) Ontology Seed Draft (r5)

Status: **Draft for review (not yet admitted to `data/ontology/ontology.cc`).**
Live `rtd-imperial` store admission and Rust work remain gated on
`weksa-lowering:ruling:conlang-start-answer`. This document stages the first 10
target-projection entries against `data/interlingua/inventory.cc` (`rev: 3`)
and the two admitted 2026-12-30 Operator rulings:

- `weksa-body:ruling:rtd-imperial-species-name-talseri`
- `weksa-body:ruling:rtd-imperial-interval-stance-pathfit`

## Schema & Admission Contract

Matches `crates/weksa/src/ontology.rs` and `store.rs`:

- **`language`:** `rtd-imperial` (passes `is_language_tag`)
- **`inventory_rev`:** `3`
- **`annotator`:** `Model { family: Google, generator: "weksa-face (draft r5, pending admission)" }`
- **`layer`:** `Layer::{Lexicon, Grammar, Discourse, Phonology, Orthography}`
- **`when`:** `Vec<Condition>` over the four singleton slots (`Stance | Discourse | Scene | Speaker`) using exact Rust `Test` variants: `AtLeast(Grade(n))`, `AtMost(Grade(n))`, `AtMostOrUnset(Grade(n))`, `Is(Flag(bool))`, `Is(Option(OptionLabel("...")))`.
- **`choice`:** `<= 200` UTF-8 bytes. Runtime instruction only; zero Matrix IDs, zero quotes, zero provenance prose.
- **`examples`:** `<= 3` strings, each `<= 120` UTF-8 bytes. *(Senhara sūri surface bundles in schematic `(L | H | Δ)` or HTR gloss form until native acoustic rendering exists.)*

## Live `inventory.cc` (`rev: 3`) Feature IDs Used Below

| ID | Slot | Name | Type |
|---|---|---|---|
| `feature:7` | `Discourse` | `certainty` | `Grade` (`0..1000`) |
| `feature:9` | `Stance` | `anger` | `Grade` (`0..1000`) |
| `feature:11` | `Stance` | `sadness` | `Grade` (`0..1000`) |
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

### `onto:rtd-imperial:1` (`Layer::Grammar`, `inventory_rev: 3`)
- **when:** `[]`
- **choice** (`175 B`): `Carry predication on L, modifiers and standing on H, stance and path-fit on Δ (f_high/f_low; omit if H=∅), and framing on shared aperture. Mark absent H as ∅ (opening=0).`
- **examples:**
  - `"(L: act | H: mod | Δ: 2:1 | aperture: open)"` (`44 B`)
  - `"(L: act | H: ∅ | aperture: open)"` (`34 B`)
- **Non-admitted notes:** Encodes `weksa-body:ruling:rtd-imperial-interval-stance-pathfit` and `high-imperial-voice-split`. Unmarked baseline sketch `[I]`: `(L, H, Δ=2:1, aperture=open)`. r2 clarifies that `Δ = f_high / f_low` is omitted when `H = ∅` (`rūn` / `nūl`), since a single voice carries no interval ratio.

### `onto:rtd-imperial:2` (`Layer::Discourse`, `inventory_rev: 3`)
- **when:** `[]`
- **choice** (`167 B`): `Keep the speech act intact. Map packet evidentiality onto L clarity: direct steady high-Q tone; inferred low-pressure breathy shimmer; reported or assumed softer wash.`
- **examples:**
  - `"(L: steady high-Q | H: lāʃa)"` (`30 B`)
  - `"(L: breathy shimmer | H: hāra)"` (`31 B`)
- **Non-admitted notes:** Reads node-level `feature:5` (`evidentiality`) from packet JSON, never in `when:`. Matches `language-design.md` §3 obligatory category 5 (`witnessed steady high-Q tone vs. inferred low-pressure breathy shimmer on performer sincerity`). `kēn` is real resistance / mastery from nothing, not an inference qualifier.

### `onto:rtd-imperial:3` (`Layer::Phonology`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Stance, feature: feature:18, test: AtLeast(Grade(600)) }]`
- **choice** (`175 B`): `Inverted restraint: compensate tension to hold Δ (or steady L if H=∅) clean against speaker load_detune. Do not flatten affect into understatement; held lock is discipline.`
- **examples:**
  - `"(L: crisp gate | Δ: locked target | speaker FM: none)"` (`54 B`)
- **Non-admitted notes:** Broadened to preserve whichever target `Δ` another active rule selects (`2:1`, `3:2`/`4:3`, or the `tāl` ache interval — audition open between `±17–27 ct` slow shimmer and `~15:8`/`17:8` semitone-off-octave rub per `language-design.md` §3) without fighting `:5`. Contrasts directly with `onto:en-US:4` (understatement). Uncompensated `load_detune` marks speaker loss of control (`:4`), not a deliberate brief mimetic/quoted `FM` flick on `H` citing a *referent's* vulgarity (`#2 TouristPull`, `#5 ChassisSwap` in `broadcast-corpus-slice-draft.md`). Note that Non-admitted notes are stripped at runtime, so `Prompt::lower` sees only the `speaker load_detune` / `speaker FM: none` phrasing and cannot yet express quoted `H` FM explicitly.

### `onto:rtd-imperial:4` (`Layer::Phonology`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Stance, feature: feature:9, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:18, test: AtMost(Grade(300)) }]`
- **choice** (`157 B`): `Uncompensated anger spills pressure into FM load_detune, beat roughness, and soft-clip smear. Read this as vulgar collapse (xūs), never righteous bluntness.`
- **examples:**
  - `"(L: clipped | H: xūs | Δ: FM detuned)"` (`39 B`)
- **Non-admitted notes:** Uses `AtMost(Grade(300))` (not `AtMostOrUnset`) per `weksa-lowering:idea:onto-map.absent-as-zero` ("omission is not a zero reading"), matching `onto:en-US:3` and `onto:ja-JP:3` (`original_corpus.rs:1243, 1287`): an angry packet with unrated `restraint` must not silently fall into tourist-only `xūs` collapse. `AtMostOrUnset` is reserved for negative exclusion guards (`:5`, `:6`, `:7`).

### `onto:rtd-imperial:5` (`Layer::Phonology`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Stance, feature: feature:16, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:18, test: AtLeast(Grade(500)) }, Condition { slot: Stance, feature: feature:15, test: AtMostOrUnset(Grade(599)) }]`
- **choice** (`133 B`): `Restrained warmth leans Δ to 3:2 or 4:3 (or warm steady L if H=∅); optional grit (sīra or kēn). Avoid soft hedging or pet names.`
- **examples:**
  - `"(L: steady | H: sīra + kēn | Δ: 3:2)"` (`39 B`)
- **Non-admitted notes:** Excludes `contempt >= 600` (`AtMostOrUnset(599)`) so it never collides with `:7`. Note the `restraint >= 500` threshold asymmetry against `:3`, `:6`, `:7`, and `:8` (`>= 600`): this lets `#E1` (`restraint: 550`) fire `:5` without `:3`; revisit whether warmth should share the `600` floor before admission. r2 adds the `H = ∅` fallback so `:5` co-selects cleanly with `:9` (`rūn` intimate speech) and makes `sīra`/`kēn` grit optional so polished studio warmth is not forced into scrap-iron register. For the mixed `affection >= 600 && contempt >= 600 && restraint >= 600` panel-host pairing (`rtd-imperial-inverted-restraint`), see Deliberately Omitted & Open Gaps below (`dao-ontology.md` §5 leaves `contempt + affection` unsettled). Ratio values `[I]`.

### `onto:rtd-imperial:6` (`Layer::Phonology`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Stance, feature: feature:11, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:18, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:16, test: AtMostOrUnset(Grade(599)) }, Condition { slot: Stance, feature: feature:15, test: AtMostOrUnset(Grade(599)) }]`
- **choice** (`130 B`): `Restrained sorrow holds steady high-Q, zero aperture sweep, no FM load_detune: the ache (tāl), Δ off-2:1 (or steady L if H=∅).`
- **examples:**
  - `"(L: steady high-Q | H: tāl | Δ: off-2:1)"` (`42 B`)
- **Non-admitted notes:** Approximates the broadcast-slice `longing_ache[I]` placeholder using `sadness + restraint`. Excludes `affection >= 600` and `contempt >= 600` (`AtMostOrUnset(599)`, 4 conditions total) so `:5`, `:6`, and `:7` are pairwise mutually exclusive in `Layer::Phonology`. In r4 (PR #125), drops the hardcoded `~15:8/17:8` ratio and forbids FM `load_detune` rather than claiming zero beat roughness: off-`2:1` ache ratio `[I]` stays open for audition per `language-design.md` §3 (`±17–27 ct` `3.6–6.9 Hz` slow shimmer, e.g. `1.98`/`2.02` or `63:32`/`65:32`, vs. `~15:8`/`17:8` `22.5–27.5 Hz` semitone-off-octave rub, which lands in roughness territory at `f_low = 180–220 Hz`).

### `onto:rtd-imperial:7` (`Layer::Phonology`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Stance, feature: feature:15, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:18, test: AtLeast(Grade(600)) }, Condition { slot: Stance, feature: feature:16, test: AtMostOrUnset(Grade(599)) }]`
- **choice** (`130 B`): `Restrained contempt holds zero heat: dry 2:1 lock (or steady L if H=∅), crisp kāl cut on L. Frame as absent sēn or limit kāl.`
- **examples:**
  - `"(L: kāl cut | H: sēn absent | Δ: 2:1)"` (`40 B`)
- **Non-admitted notes:** Excludes `affection >= 600` (`AtMostOrUnset(599)`) so it never collides with `:5`.

### `onto:rtd-imperial:8` (`Layer::Discourse`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Discourse, feature: feature:7, test: AtLeast(Grade(800)) }, Condition { slot: Scene, feature: feature:21, test: Is(Flag(false)) }, Condition { slot: Stance, feature: feature:18, test: AtLeast(Grade(600)) }]`
- **choice** (`158 B`): `High-certainty public verdict (lāʃa): hold active Δ long enough to measure (leave Δ choice to stance rules; 9:4-5:2 awe; L-only if H=∅), public witness.`
- **examples:**
  - `"(L: verdict | H: lāʃa | Δ: held target)"` (`42 B`)
- **Non-admitted notes:** Scoped to `in_group == false` (mutually exclusive with `:9`) and `restraint >= 600` (mutually exclusive with `:4` uncompensated anger smear). In r3 (`PR #120`), drops the hardcoded `2:1 default` so `:8` owns holding duration and public witness (`lāʃa`) only and leaves `Δ` selection to stance rules (`:5`, `:6`, `:7`, or an eventual mixed rule), keeping mixed pairings like `#P3` cleanly unset rather than flattened to `2:1`. The `9:4-5:2 awe` note remains inline temporarily until `awe[I]` exists in `inventory.cc`. Note: if `in_group` is unset on a neutral scene, `:8` will not fire — consider an explicit `public_witness` `Scene` feature once inventory expands.

### `onto:rtd-imperial:9` (`Layer::Discourse`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Scene, feature: feature:21, test: Is(Flag(true)) }, Condition { slot: Scene, feature: feature:20, test: AtLeast(Grade(650)) }]`
- **choice** (`153 B`): `Intimate in-group speech (rūn): narrow muted shared aperture, warm low-pressure L, optional explicit high=∅. Keep distinct from wide public spectacle.`
- **examples:**
  - `"(L: warm low-P | H: ∅ | aperture: narrow)"` (`43 B`)
- **Non-admitted notes:** Already mutually exclusive with `:8` and `:10` via `in_group` (`true` vs. `false`), so intimate in-group speech keeps `rūn` register at any certainty (matching `en-US:12` and `ja-JP:12` in `ontology.cc`).

### `onto:rtd-imperial:10` (`Layer::Discourse`, `inventory_rev: 3`)
- **when:** `[Condition { slot: Scene, feature: feature:21, test: Is(Flag(false)) }, Condition { slot: Scene, feature: feature:19, test: Is(Option(OptionLabel("above"))) }]`
- **choice** (`156 B`): `Out-group downward status: keep qualifiers explicit and standing clearly marked without assuming addressee vocal morphology or linearizing a native speaker.`
- **examples:**
  - `"(L: plain clause | H: explicit standing)"` (`40 B`)
- **Non-admitted notes:** Narrowed from r0 so a Talseri master addressing a lower-standing Talseri tourist is not forced into `tūru` linear unfolding, and equal/higher client-species masters are not missed. In r5 (PR #136), the runtime example drops the leftover `Δ: 2:1` so `Layer::Discourse` leaves `Δ` selection to stance rules (`:5`, `:6`, `:7`), matching `:8` (r3, PR #120) so `#P3` and `#P4` stay cleanly unset. Context: **unruled `#weksa` remark** (2026-12-30T02:00:56Z, `@meta:gamecult.org`, `$q5nYbVM5YfLtTQrr4HMzs5mh7-5XnKZbIa42YX3fRIg`): *"Worth noting that the Empire is ridiculously cosmopolitan, I don't think the Talseri would even be a majority, though the species that can and want to integrate are far fewer than the total number of client species."*

---

## Deliberately Omitted & Open Gaps

- **Mixed restrained affects (`affection + contempt`, `sadness + affection`, `sadness + contempt`):** `:5`, `:6`, and `:7` are pairwise mutually exclusive in `Layer::Phonology` (`:5`/`:7` take precedence over `:6` on `sadness + affection` or `sadness + contempt`, and neither `:5` nor `:7` fires on `affection + contempt`). The dedicated panel-host mixed rule (`3:2` proximity alternating with pure high-Q off-`2:1` ache-rub, audition open in `language-design.md` §3, `rtd-imperial-inverted-restraint`) waits on `dao-ontology.md` §5 settling `contempt + affection` semantics.
- **`shame` (`feature:17`):** Omitted because `dao-ontology.md` §§1 and 5 leave open whether imperial `shame` denotes *waste of a gift / breach of the Way* or felt inner-state guilt.
- **Addressee vocal morphology (`tūru` vs. twin-syrinx):** Not present in `Scene` (`inventory.cc` rev 3). A dedicated addressee-morphology or adapter feature is needed before conditioning linear unfolding vs. simultaneous `Δ` lock.
- **Unmodeled imperial affects (`longing_ache[I]`, `awe[I]`):** Absent from `inventory.cc` rev 3; `:6` and `:8` approximate them until inventory expansion is ruled.
- **Public witness vs. private scene:** Currently approximated via `in_group` + `intimacy`; a dedicated `Scene` axis (`staged_for_audience`) would separate formal gallery commentary from ordinary out-group speech.
- **Third-party actor path-fit & `rtd.decoration_state`:** Handled downstream by the GF planner, not flat `ontology::select`.
