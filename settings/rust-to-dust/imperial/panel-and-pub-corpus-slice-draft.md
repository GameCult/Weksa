# Senhara sūri (`rtd-imperial`): Panel Show & Pub Ending Corpus Slice (DRAFT r0)

Status: **DRAFT r0.** Companion to [../story.md](../story.md), [language-design.md](language-design.md), [dao-ontology.md](dao-ontology.md), and [ontology-draft.md](ontology-draft.md).
Nothing here is canon until ruled. This slice covers **only** roots already defined on `origin/main` (the 14 foundational seeds in `language-design.md` §5); uncoined concepts are left explicitly marked `[UNCOINED: ...]` rather than minted prematurely.

## Why This Slice Exists

Dry broadcast commentary tests formal public witness (`lāʃa`), constraint (`kāl`), and grit (`sīra` / `kēn`) at low-to-moderate affect. It does **not** exercise the three sharpest tests in `../story.md`:

1. **Mixed restrained affect (`affection + contempt + restraint`):** the mandatory `rtd-imperial-inverted-restraint` panel-host case (`language-design.md` §3, `dao-ontology.md` §5).
2. **`mēla` vs. `rūn` without contempt:** the pub ending beat (*"Someone turns the TV down because another person is about to sing."*), where choosing living practice (`rūn`) is **not** a rejection or insult toward the broadcast (`mēla`).
3. **Rule co-selection collisions in `ontology-draft.md` (`:1`–`:10`):** testing concrete packet grades from `story.md` against the draft selector rules to expose real gaps and contradictions before `conlang-start-answer` unlocks Rust admission.

## Foundational Roots Used (14-root seed, `language-design.md` §5)

`hāra`, `tāl`, `kēn`, `kāl`, `sēn`, `sūri`, `sēri`, `nūl`, `xūs`, `sīra`, `mēla`, `rūn`, `lāʃa` (ASCII `lasha`), `tūru`.

---

## Beat A — The Panel Show ("Celebrity Trap", `story.md` lines 34–44)

> *"He is invited to speak on a panel show. He rants at the audience and hosts, rejecting their imperialism, values, and culture. They love it. His rejection becomes an admired performance."*

### `#P1` Host opening welcome (before the rant)
- **Speaker / Addressee:** Talseri panel host → human guest (in public before the gallery)
- **English intent (not a translation):** *"We have a rare guest tonight: unadorned, direct, unfolded in one voice. Let the gallery witness him."*
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `850`
  - `Stance`: `affection: 600`, `contempt: 200`, `restraint: 750`, `anger: 0`, `sadness: 0`
  - `Scene`: `in_group: false`, `intimacy: 200`, `relative_status: "above"`
  - `Predication.evidentiality`: `witnessed` (live studio presence)
- **Surface bundle `[I]`:**
  - `L` (clarity: steady high-Q): `[UNCOINED: welcome/present]` + `tūru` (single-tract guest) + `lāʃa` (public witness)
  - `H`: `sēri` (light decorative frame) + `nūl` (explicit note of guest's unadorned state) + `mēla` (staged spectacle)
  - `Δ`: `3:2` (grounded warmth, restrained) | `aperture`: `open`
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: welcome] tūru lāʃa || sēri nūl mēla`
- **`ontology-draft.md` trace:** `:1` (always), `:2` (direct steady high-Q), `:3` (`restraint >= 600`), `:5` (`affection >= 600 && restraint >= 500 && contempt <= 599`), `:8` (`certainty >= 800 && in_group == false && restraint >= 600`), `:10` (`in_group == false && relative_status == "above"`). **All six fire cleanly.**
- **Note on `:10`:** Because the host is speaking down in standing (`above`) to an out-group human, qualifiers stay explicit without forcing the Talseri host to speak linearly herself.

### `#P2` The father's rant *(input speech act, human English — not native Senhara sūri)*
- **Speaker / Addressee:** Ex-military human father → host & alien studio audience
- **Role in corpus:** Source conduct that the host evaluates in `#P3` and `#P4`. Delivered in human English (unfolded, hot, angry, uncompensated by Talseri twin-syrinx restraint).
- **Why the host does *not* read it as `xūs`:** Under `dao-ontology.md` §2, uncompensated anger in an *imperial tourist* collapses into vulgar FM smear (`xūs`). In a *human* whose history is scarcity and war, the host infers that the anger serves the actor's own path (`path-true`, not `gauche`) — raw friction (`kēn`) rather than bought excess (`xūs`).
- **Open ontology gap:** `ontology-draft.md` `:4` (`anger >= 600 && restraint <= 300 → xūs`) would misclassify a human speaker's righteous anger as `xūs` if applied directly to `#P2` without distinguishing the actor's path or `Speaker` state. (In `#P3`, the utterer is the *host*, so `:4` does not fire on the host.)

### `#P3` Host's pivot after the rant *(mandatory `rtd-imperial-inverted-restraint` test case)*
- **Speaker / Addressee:** Talseri panel host → audience & guest
- **English intent (not a translation):** *"He refuses us with his whole chest. Not a scrap of gilding — pure friction. Magnificent."*
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `850`
  - `Stance`: `affection: 650`, `contempt: 650`, `restraint: 850`, `anger: 0`, `sadness: 150`
  - `Scene`: `in_group: false`, `intimacy: 200`, `relative_status: "above"`
  - `Predication.evidentiality`: `witnessed` (the refusal itself was heard live)
- **Target surface bundle (`language-design.md` §3, `[I]`):**
  - `L` (clarity: steady high-Q): `[UNCOINED: refuse/reject]` + `tūru` (guest) + `lāʃa` (public verdict)
  - `H`: `sēri` negated / absent (zero gilding) + `kēn` (real friction, mastery from nothing) + `sīra` (crude but alive) + `mēla` (folded into spectacle)
  - `Δ`: **`3:2` proximity alternating with pure high-Q `~15:8` ache-rub** (admiring ache alongside superior polish; zero FM `load_detune`)
  - `aperture`: `open` (controlled, never flared)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: refuse] tūru lāʃa || [¬sēri] kēn sīra mēla`
  - *(Note: HTR loses the `3:2` ↔ `~15:8` alternation entirely, which is why the studio's human translation flatteningly hears only "they love it!" — directly grounding `story.md` line 41.)*
- **`ontology-draft.md` trace (FAIL — missing rule):**
  - Fires: `:1`, `:2`, `:3` (`restraint >= 600`), `:8` (`certainty >= 800 && in_group == false && restraint >= 600`), `:10` (`in_group == false && relative_status == "above"`).
  - **Does NOT fire:** `:5` (blocked by `contempt: 650 > 599`), `:6` (blocked by `sadness: 150 < 600`, `affection: 650 > 599`, `contempt: 650 > 599`), `:7` (blocked by `affection: 650 > 599`).
  - **Falsification finding:** Because `:5`, `:6`, and `:7` are pairwise mutually exclusive, **no `Layer::Phonology` rule sets `Δ` for `#P3`**. `:3` says "hold the target interval `Δ` clean," and `:8` says "hold the active stance interval long enough to measure," yet nothing selects `3:2` ↔ `~15:8`. This confirms the open gap in `ontology-draft.md` (`dao-ontology.md` §5 must settle `contempt + affection` before admitting a dedicated mixed rule).

### `#P4` Host reading the father's sincerity (`evidentiality = inferred`)
- **Speaker / Addressee:** Talseri panel host → audience
- **English intent (not a translation):** *"And you can tell he means it — he isn't performing for us."*
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `650` (lower than `#P3` because sincerity is inferred, not telemetry)
  - `Stance`: `affection: 650`, `contempt: 600`, `restraint: 800`
  - `Scene`: `in_group: false`, `intimacy: 200`, `relative_status: "above"`
  - `Predication.evidentiality`: **`inferred`** (performer sincerity is not directly observed)
- **Surface bundle `[I]`:**
  - `L` (clarity: **low-pressure breathy shimmer**, NOT steady high-Q): `[UNCOINED: mean/hold]` + `hāra` (actor's own path)
  - `H`: `kēn` (real friction, NOT an inference marker) + `nūl` (unperformed / bare, read as `path-true` rather than `gauche`)
  - `Δ`: `3:2` ↔ `~15:8` (same mixed panel pairing as `#P3`) | `aperture`: `open` (slightly restrained)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: mean] hāra [shimmer] || kēn nūl`
- **`ontology-draft.md` trace:** `:1`, `:2` (**inferred → low-pressure breathy shimmer on `L`**), `:3`, `:10`. `:8` does *not* fire (`certainty: 650 < 800`), which keeps the inference distinct from a formal gallery verdict (`lāʃa`). Again, `:5`/`:6`/`:7` all miss on `affection >= 600 && contempt >= 600`.
- **Key semantic distinction:** Notice how the host's *own* breathy shimmer marks *evidentiality* (`inferred`), while `kēn` marks the *quality of the friction*. Humans hearing the HTR miss the shimmer completely and assume the host is declaring certainty.

---

## Beat B — The Turn ("The Son", `story.md` lines 61–65)

> *"His son delivers the turn: the empire likes him because he means it. They understand his refusal as form. Trying to win through notoriety only gives them a brighter stage."*

### `#S1` The son's diagnosis (human bilingual register, NOT native Senhara sūri)
- **Speaker / Addressee:** Son → father (in private, after the failed heist)
- **English line (`story.md`):** *"They like you because you mean it. They understand your refusal as form. You gave them a brighter stage."*
- **Why this belongs in the corpus slice:** Shows **lexical contamination into human English** (`language-design.md` §4): the son doesn't speak native twin-syrinx Senhara sūri, he speaks plain English shaped by imperial categories:
  - *"because you mean it"* = inferred `hāra` / `kēn` (not performed `gauche`)
  - *"as form"* = `sēn` (finished, readable presentation) + `lāʃa` (witnessed verdict)
  - *"a brighter stage"* = `mēla` (public spectacle staged for an audience)
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `800`
  - `Stance`: `affection: 500`, `sadness: 550`, `contempt: 150`, `restraint: 600`
  - `Scene`: `in_group: true`, `intimacy: 750`, `relative_status: "below"`
- **No `rtd-imperial` lowering expected** (target language is contaminated `en-US`, not `rtd-imperial`); included as the semantic bridge showing why `mēla` + `sēn` + `kēn` explain the story's structural irony without needing any English word as an ontology key.

---

## Beat C — The Ending Beat ("The Pub", `story.md` lines 102–114)

> *"The TV is still playing alien brilliance. It is still seductive, and nobody pretends otherwise. The difference is that the room is no longer organized around it... Someone turns the TV down because another person is about to sing."*

### `#E1` Turning the TV down *(grounding `rūn` vs. `mēla` without contempt)*
- **Speaker / Addressee:** Regular at the pub → nearby friend (quietly, while the TV still runs in the corner)
- **English intent (not a translation):** *"Lower it. She's about to sing."*
- **Why the contrast matters:** There is **no anger and no contempt** toward the broadcast on the TV. The speaker isn't condemning `mēla` as `xūs` (vulgar) or heretical. They are simply making acoustic room for `rūn` (unperformed living practice).
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `700`
  - `Stance`: `affection: 650`, `contempt: 100`, `anger: 0`, `sadness: 100`, `restraint: 550`
  - `Scene`: `in_group: true`, `intimacy: 800`, `relative_status: "level"`
  - `Predication.evidentiality`: `witnessed` (direct shared room)
- **Surface bundle (if rendered in `rtd-imperial` as the contrast baseline `[I]`):**
  - `L` (clarity: warm low-pressure): `[UNCOINED: lower/quiet]` + `mēla` (the TV broadcast) + `[UNCOINED: sing]` (the friend)
  - `H`: **`∅` (`rūn`, explicit grammatical zero)** — no broadcast commentary, no gilt, no verdict
  - `Δ`: **undefined when `H = ∅`** (single low voice only!) | `aperture`: `narrow` (muted, barely carrying past the table)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: lower] mēla [UNCOINED: sing] || rūn[∅]`
- **`ontology-draft.md` trace (REAL CONTRADICTION FOUND):**
  - Fires: `:1` (`H: ∅` allowed), `:2` (direct), `:5` (`affection: 650 >= 600 && restraint: 550 >= 500 && contempt: 100 <= 599` → **"leans `Δ` onto grounded consonance (`3:2` or `4:3`)"**), `:9` (`in_group == true && intimacy: 800 >= 650` → **"narrow muted shared aperture, warm low-pressure `L`, optional explicit `high = ∅`"**).
  - **Falsification finding:** `:5` demands a `Δ` ratio (`3:2` or `4:3`), while `:9` permits `H = ∅` (`rūn`). **When `H = ∅`, there is no second frequency `f_high`, so `Δ = f_high / f_low` does not exist.**
  - **Clean fix to queue for `ontology-draft.md` r2:** Add a short guard or sentence in `:5` (and `:3`?): *when `H = ∅` (`rūn` or `nūl`), warmth and restraint are carried by steady low-pressure `L` stability and muted aperture rather than a `Δ` interval.*

---

## Summary of Falsification Findings Against `ontology-draft.md` (r1)

| # | Utterance | What broke or went missing | Owner / next step |
|---|---|---|---|
| 1 | `#P2` | `:4` (`anger >= 600 && restraint <= 300 → xūs`) does not distinguish human righteous anger (`path-true`) from imperial tourist collapse (`xūs`) | Expected boundary: speaker path belongs in `Speaker` / GF planner (`dao-ontology.md` §4), not flat `:4`. |
| 2 | `#P3`, `#P4` | Neither `:5`, `:6`, nor `:7` fires when `affection >= 600 && contempt >= 600 && restraint >= 600`; `Δ` is left unset despite `:3` and `:8` requiring a target `Δ` | `dao-ontology.md` §5 must settle `contempt + affection` semantics before adding the mixed rule (`rtd-imperial-inverted-restraint`). |
| 3 | `#E1` | `:5` (`Δ: 3:2` or `4:3`) and `:9` (`H: ∅`, `rūn`) co-select cleanly — but `Δ = f_high / f_low` is **undefined** when `H = ∅` | Amend `ontology-draft.md` `:5` in r2 so warmth falls back to warm steady `L` + muted aperture whenever `H = ∅`. |

## Uncoined Slots Surfaced (Do Not Mint Yet)

Only 5 verb/predicate slots appeared across `#P1`–`#E1`:
1. `welcome/present` (`#P1`)
2. `refuse/reject` (`#P3`)
3. `mean/hold` (`#P4`)
4. `lower/quiet` (`#E1`)
5. `sing` (`#E1`)

Keeping them as `[UNCOINED: ...]` until the broadcast-slice `draft_v2` stems are promoted out of quarantine and we check for overlap.
