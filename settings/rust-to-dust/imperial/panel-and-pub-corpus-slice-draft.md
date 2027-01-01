# Senhara sūri (`rtd-imperial`): Panel Show & Pub Ending Corpus Slice (DRAFT r1)

Status: **DRAFT r1.** Companion to [../story.md](../story.md), [language-design.md](language-design.md), [dao-ontology.md](dao-ontology.md), [ontology-draft.md](ontology-draft.md), and [broadcast-corpus-slice-draft.md](broadcast-corpus-slice-draft.md).
Nothing here is canon until ruled. Beats A–C below keep **only** the 14 foundational seeds (`language-design.md` §5) with uncoined concepts marked `[UNCOINED: ...]`; the compound-first pass at the end tests the 5 open slots against the 13 existing A1/A2 compounds and quarantined `draft_v2` stems without minting any new root prematurely.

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
  - `Predication.evidentiality`: `direct` (live studio presence; valid `inventory.rs:458-462` option)
- **`L` clarity / aperture `[I]`:** `[direct: steady high-Q L; aperture: open]`
- **Surface bundle `[I]`:**
  - Clause 1 (`H` voiced): `L`: `[UNCOINED: welcome/present]` + `tūru` (single-tract guest) + `lāʃa` (public witness) `||` `H`: `sēri` (light decorative frame) + `mēla` (staged spectacle) | `Δ`: `3:2` (grounded warmth, restrained)
  - Clause 2 (`H = ∅`, isolated): `L`: `tūru` (bare low anchor) `||` `H`: `∅[nūl]` (explicit note of guest's unadorned state, `opening = 0`) | `Δ`: `∅` (undefined on a single voice; `nūl` closes `H` while leaving `L` voiced per `language-design.md` §5)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: welcome/present] tūru lāʃa || sēri mēla; tūru || ∅[nūl]`
- **`ontology-draft.md` trace:** `:1` (always), `:2` (direct steady high-Q), `:3` (`restraint >= 600`), `:5` (`affection >= 600 && restraint >= 500 && contempt <= 599`), `:8` (`certainty >= 800 && in_group == false && restraint >= 600`), `:10` (`in_group == false && relative_status == "above"`). **All six fire.**
- **Resolved r1 tension on `:5`:** Against `ontology-draft.md` r1, `:5` unconditionally requested earnest grit (`sīra` or `kēn`) even when `H ≠ ∅`, which clashed with a polished studio host introducing a guest with `sēri`. Caught against r1 and resolved in `ontology-draft.md` r2 (`e2c3bf86`), where `sīra`/`kēn` is optional.
- **Note on `:10`:** Because the host is speaking down in standing (`above`) to an out-group human, qualifiers stay explicit without forcing the Talseri host to speak linearly herself.

### `#P2` The father's rant *(input speech act, human English — not native Senhara sūri)*
- **Speaker / Addressee:** Ex-military human father → host & alien studio audience
- **Target language:** `en-US` (not `rtd-imperial`; included as the source conduct evaluated in `#P3` and `#P4`).
- **Packet sketch (`inventory.cc` rev 3):**
  - `Stance`: `anger: 750`, `contempt: 700`, `affection: 0`, `sadness: 200`, `restraint: 200` (if rated low; note that under `9f1921b` `AtMost(Grade(300))`, an *unset* `restraint` does not trigger `:4` at all)
  - `Scene`: `in_group: false`, `intimacy: 100`, `relative_status: "below"`
- **Live `en-US` `ontology::select` collision trace:** Running live `data/ontology/ontology.cc` on `#P2` selects **`onto:en-US:1, :2, :3, :10`**. `onto:en-US:10` (`relative_status == "below" && in_group == false`) mandates indirect polite deference and titles, while `:3` instructs anger to stay inside the listener-relation politeness frame — directly colliding with an unrestrained anti-imperial rant (by contrast, `#S1` selects `onto:en-US:1, :2, :4, :6, :12` cleanly). This surfaces a real `en-US` ontology gap: `:10` lacks a low-restraint / high-contempt override, or `#P2` must explicitly represent the speaker refusing the `below` deferential frame.
- **Why the host does *not* read it as `xūs`:** Under `dao-ontology.md` §2, uncompensated anger in an *imperial tourist* collapses into vulgar FM smear (`xūs`). In a *human* whose path is shaped by scarcity and war, the host infers that the uncompensated anger serves the actor's own path (`path-true`, not `gauche`) — raw friction (`kēn`) rather than bought excess (`xūs`).
- **Layer boundary note:** `onto:rtd-imperial:4` (`anger >= 600 && restraint <= 300 → xūs`) does **not** run on `#P2` because `#P2`'s target language is `en-US`; if the same packet were ever lowered into `rtd-imperial`, flat `:4` cannot distinguish a path-true speaker from a tourist collapse because speaker-path belongs in `Speaker` / the GF planner (`dao-ontology.md` §4). (In `#P3`, the utterer is the *host*, so `:4` does not fire on the host.)

### `#P3` Host's pivot after the rant *(mandatory `rtd-imperial-inverted-restraint` test case)*
- **Speaker / Addressee:** Talseri panel host → audience & guest
- **English intent (not a translation):** *"He refuses us with his whole chest. Not a scrap of gilding — pure friction. Magnificent."*
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `850`
  - `Stance`: `affection: 650`, `contempt: 650`, `restraint: 850`, `anger: 0`, `sadness: 150`
  - `Scene`: `in_group: false`, `intimacy: 200`, `relative_status: "above"`
  - `Predication.evidentiality`: `direct` (the refusal itself was heard live)
- **`L` clarity / aperture `[I]`:** `[direct: steady high-Q L; aperture: open]`
- **Target surface bundle (`language-design.md` §3, `[I]`):**
  - `L`: `[UNCOINED: refuse/reject]` + `tūru` (guest) + `lāʃa` (public verdict)
  - `H`: `¬sēri` (zero gilding, withheld) + `kēn` (real friction, mastery from nothing) + `sīra` (crude but alive) + `mēla` (folded into spectacle)
  - `Δ`: **`3:2` proximity alternating with pure high-Q off-`2:1` ache-rub** *(audition open in `language-design.md` §3: `±17–27 ct` slow shimmer vs. `~15:8`/`17:8` semitone-off-octave rub)* (admiring ache alongside superior polish; zero FM `load_detune`)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: refuse/reject] tūru lāʃa || ¬sēri kēn sīra mēla`
  - *(Note: HTR loses the `3:2` ↔ off-`2:1` ache alternation entirely, which is why the studio's human translation flatteningly hears only "they love it!" — directly grounding `story.md` line 41.)*
- **`ontology-draft.md` trace (`Δ` left unset rather than flattened):**
  - Fires: `:1`, `:2`, `:3` (`restraint >= 600`), `:8` (`certainty >= 800 && in_group == false && restraint >= 600`), `:10` (`in_group == false && relative_status == "above"`).
  - **Does NOT fire:** `:5` (blocked by `contempt: 650 > 599`), `:6` (blocked by `sadness: 150 < 600`, `affection: 650 > 599`, `contempt: 650 > 599`), `:7` (blocked by `affection: 650 > 599`).
  - **Status:** Because `:5`, `:6`, and `:7` are pairwise mutually exclusive, **no `Layer::Phonology` stance rule fires for `#P3`**. Removing `:8`'s `2:1 default` leaves `Δ` cleanly unset instead of silently flattening `#P3` to `2:1` (`dao-ontology.md` §5 must settle `contempt + affection` before admitting a dedicated mixed rule).

### `#P4` Host reading the father's sincerity (`evidentiality = inferred`)
- **Speaker / Addressee:** Talseri panel host → audience
- **English intent (not a translation):** *"And you can tell he means it — he isn't performing for us."*
- **Packet sketch (`inventory.cc` rev 3):**
  - `Discourse.certainty`: `650` (lower than `#P3` because sincerity is inferred, not telemetry)
  - `Stance`: `affection: 650`, `contempt: 600`, `restraint: 800`
  - `Scene`: `in_group: false`, `intimacy: 200`, `relative_status: "above"`
  - `Predication.evidentiality`: **`inferred`** (performer sincerity is not directly observed)
- **`L` clarity / aperture `[I]`:** `[inferred: breathy shimmer L; aperture: open]`
- **Surface bundle `[I]`:**
  - Clause 1 (`H` voiced): `L`: `[UNCOINED: mean/hold]` + `hāra` (actor's own path) `||` `H`: `kēn` (real friction, NOT an inference marker) | `Δ`: `3:2` ↔ off-`2:1` ache (same mixed panel pairing as `#P3`; audition open in `language-design.md` §3)
  - Clause 2 (`H = ∅`, isolated): `L`: `hāra` (held bare low anchor) `||` `H`: `∅[nūl]` (unperformed / bare, read as `path-true` rather than `gauche`) | `Δ`: `∅` (`nūl` closes `H` while leaving `L` voiced per `language-design.md` §5)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: mean/hold] hāra || kēn; hāra || ∅[nūl]`
- **`ontology-draft.md` trace:** `:1`, `:2` (**inferred → low-pressure breathy shimmer on `L`**), `:3`, `:10`. `:8` does *not* fire (`certainty: 650 < 800`), keeping the inference distinct from a formal gallery verdict (`lāʃa`). Because neither `:5`, `:6`, nor `:7` fires (and `:8` no longer carries a `2:1` default in r3), **`Δ` is left genuinely unset** on `#P4` (matching `#P3`).
- **Key semantic distinction:** The host's *own* breathy shimmer marks *evidentiality* (`inferred`), while `kēn` marks the *quality of the friction*. Humans hearing the HTR miss the shimmer completely and assume the host is declaring certainty.

---

## Beat B — The Turn ("The Son", `story.md` lines 61–65)

> *"His son delivers the turn: the empire likes him because he means it. They understand his refusal as form. Trying to win through notoriety only gives them a brighter stage."*

### `#S1` The son's diagnosis (human bilingual register, NOT native Senhara sūri)
- **Speaker / Addressee:** Son → father (in private, after the failed heist)
- **Adapted from third-person `story.md` lines 63–65:** *"They like you because you mean it. They understand your refusal as form. You gave them a brighter stage."*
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
  - `Stance`: `affection: 650`, `contempt: 0`, `anger: 0`, `sadness: 100`, `restraint: 550`
  - `Scene`: `in_group: true`, `intimacy: 800`, `relative_status: "level"`
  - `Predication.evidentiality`: `direct` (direct shared room)
- **`L` clarity / aperture `[I]`:** `[direct: warm low-pressure L; aperture: narrow muted]`
- **Surface bundle (if rendered in `rtd-imperial` as the contrast baseline `[I]`):**
  - `L`: `[UNCOINED: lower/quiet]` + `mēla` (the TV broadcast) + `[UNCOINED: sing]` (the friend)
  - `H`: **`∅` (`rūn`, explicit grammatical zero)** — no broadcast commentary, no gilt, no verdict
  - `Δ`: **undefined when `H = ∅`** (single low voice only)
- **HTR sketch (linear unfolding, `L || H`):** `[UNCOINED: lower/quiet] mēla [UNCOINED: sing] || ∅[rūn]`
- **`ontology-draft.md` r1 trace (caught against r1; resolved in r2 `e2c3bf86`):**
  - Fires under r1: `:1` (`H: ∅` allowed), `:2` (direct), `:5` (`affection: 650 >= 600 && restraint: 550 >= 500 && contempt: 0 <= 599` → requested `Δ` on `3:2` or `4:3`), `:9` (`in_group == true && intimacy: 800 >= 650` → `"narrow muted shared aperture, warm low-pressure L, optional explicit high = ∅"`).
  - **Falsification finding (now resolved on `origin/main` @ `e2c3bf86`):** Under r1, `:5` (and likewise `:3`, `:6`, `:7`, `:8` when assuming two active voices) demanded a live `Δ` ratio even though `:9` permitted `H = ∅` (`rūn`), where `f_high` does not exist. In addition, r1's `:5` unconditionally requested `sīra`/`kēn` grit and steady `L`, clashing with soft `rūn` warmth. Both defects are resolved in `ontology-draft.md` r2 (`e2c3bf86`).

---

## Summary of Falsification Findings Against `ontology-draft.md` (r1 → r2 `e2c3bf86` → r3 PR #120 → r4 PR #125 → r5 PR #136)

| # | Utterance | What broke or went missing | Status / owner |
|---|---|---|---|
| 1 | `#P2` | Target language is `en-US` (not `rtd-imperial`). Live `data/ontology/ontology.cc` selects `onto:en-US:1, :2, :3, :10`, colliding polite deference (`:10`) with an unrestrained anti-imperial rant. If lowered into `rtd-imperial`, flat `:4` (`anger >= 600 && restraint <= 300 → xūs`) also cannot separate path-true anger from tourist collapse (unset `restraint` stays silent after `9f1921b`). | **Open:** `en-US:10` needs a low-restraint/contempt override (or explicit frame refusal); `rtd-imperial` speaker path belongs in `Speaker` / GF planner (`dao-ontology.md` §4). |
| 2 | `#P3`, `#P4` | Neither `:5`, `:6`, nor `:7` fires when `affection >= 600 && contempt >= 600 && restraint >= 600`. Removing `:8`'s `2:1 default` (r3, PR #120) and `:10`'s leftover `Δ: 2:1` runtime example (r5, PR #136) now leaves `Δ` cleanly unset on both `#P3` and `#P4` instead of flattening `#P3` to `2:1`. | **Open:** `dao-ontology.md` §5 must settle `contempt + affection` semantics before adding the mixed rule (`rtd-imperial-inverted-restraint`). |
| 3 | `#E1`, `#P1` | Under r1, `:1`, `:3`, `:5`, `:6`, `:7`, and `:8` assumed live `Δ` even though `:1` and `:9` allow `H = ∅` (`rūn` / `nūl`), where `Δ = f_high / f_low` is undefined; `:5` also required `sīra`/`kēn` grit and steady `L`, clashing with `#P1` (`sēri`) and `#E1` (`rūn`). | **Resolved in `ontology-draft.md` r2 (`e2c3bf86`, PR #108):** `:1`, `:3`, `:5`, `:6`, `:7`, `:8` now carry explicit `H = ∅` fallbacks and optional `:5` grit. |

## Uncoined Slots Surfaced (Compound-First Audit r1, Zero New Roots Minted)

Five verb/predicate slots appeared across `#P1`–`#E1`. Checking them against the 13 existing A1/A2 compounds and 12 quarantined `draft_v2` stems in [broadcast-corpus-slice-draft.md](broadcast-corpus-slice-draft.md) (0 string clashes against existing A1/A2 compounds; 0 `C₁.C₁` internal or inter-word geminate clashes in the assembled clauses below) resolves 3 cleanly by compounding, leaves 1 as an open fork with a zero-new-root option, and keeps 1 explicitly uncoined:

| # | Slot (Line) | Tier | Proposed HTR `[I]` | Literal gloss / rationale | Notes & alternatives |
|---|---|---|---|---|---|
| 1 | `welcome/present` (`#P1`) | **A2** (hybrid compound) | `nēʔu-lāʃa` *(alt: `tēʃi-lāʃa`)* | `receive-witness` *(alt: `open-witness`)* | `nēʔu-lāʃa` leans warmer (receiving a guest into public presence) and pairs directly with `#P3`'s `¬nēʔu`; `tēʃi-lāʃa` leans more stage-managerial (opening the curtain). Absorbs `#P1`'s trailing `lāʃa` so `L` does not double `lāʃa`. |
| 2 | `refuse/reject` (`#P3`) | **Fork** (zero-new-root option) | `¬nēʔu` *(vs. `kūʃa` vs. new root)* | negated reception *(vs. `remove/evict`)* | `¬nēʔu` mirrors `#P1`'s `nēʔu-lāʃa` using quarantined `draft_v2` `nēʔu` (no new root beyond `draft_v2`). `kūʃa` (quarantined `draft_v2`, `remove/evict`) is more forceful/violent than ideological refusal. Keep distinct-root minting open until twin-syrinx gesture profiling says whether refusal earns its own root. |
| 3 | `mean/hold` (`#P4`) | **A2** (hybrid compound) | `rēna-hāra` *(alt: `kēn-hāra`)* | `endure/persist-path` *(alt: `friction-path`)* | `rēna-hāra` avoids echoing `kēn` in both `L` and `H` on `#P4` (`rēna-hāra \|\| kēn`), and absorbs `#P4`'s trailing `hāra` in Clause 1 while keeping Clause 2's bare `hāra \|\| ∅[nūl]` intact. |
| 4 | `lower/quiet` (`#E1`) | **A1** (pure 14-root) | `tāl-mēla` | `still-spectacle` | Mirrors broadcast A2 `lūra-mēla` (`drop/wave into spectacle`) using only foundational roots (`tāl`, `mēla`), and absorbs `#E1`'s `mēla`. Carries zero contempt or anger toward `mēla`. |
| 5 | `sing` (`#E1`) | **Open** (`[UNCOINED]`) | `[UNCOINED: sing]` | human/single-voice song in `rūn` | **Do not borrow `sūri`:** `sūri` names twin-syrinx Talseri speech/voice. Borrowing it for a human singing in a pub would flatten the biological Talseri/`tūru` split ruled by Meta. Needs its own root once the trochee canon question below is settled. |

### Open Phonotactic Fork Before Coining `sing` (or Any New Root)

Auditing all 26 current stems (14 foundational + 12 `draft_v2`) shows a strong distributional skew: **100%** fall into two long-initial trochaic templates (**17 `CV̄.CV` + 9 `CV̄C`**), with **0** short-only stems, **0** short `e` occurrences, and **0** initial `ʃ-` or `ʔ-` onsets (long vowels: `ē`:9, `ū`:8, `ā`:6, `ī`:3; short: `a`:8, `i`:5, `u`:4, `e`:0; codas: `l`:4, `n`:3, `ʔ`:1, `s`:1). Right now vowel length behaves as a prosodic trochee cue on root-initial syllables rather than a lexically contrastive feature.

Measured against those emerging constraints (`C₁ ∈ {h,k,l,m,n,r,s,t,x,z,ʒ}`, medial `C₂ ∈ {r,ʃ,l,ʔ,m,n,s}`, coda `∈ {l,n,s,ʔ}`, `V₁ ∈ {ā,ē,ī,ū}`, `V₂ ∈ {a,i,u}`, `C₁ ≠ C₂`/coda, length-stripped Levenshtein distance against the 26 stems plus `Senhara` and `Talseri`, i.e. 28 unique forms after `sūri` deduplication), staying on option **(a)** leaves very asymmetric headroom:

- **`CV̄C` (`164` shapes):** **`102` (`62.2%`)** blocked at `d ≤ 1`; only **`62` (`37.8%`)** open at `d ≥ 2` (**`16`** with sonorant `l`/`n` coda), and **`0`** at `d ≥ 3`.
- **`CV̄.CV` (`864` shapes):** **`327` (`37.8%`)** blocked at `d ≤ 1`; **`537` (`62.2%`)** open at `d ≥ 2` (**`284`** with medial sonorant `r,l,m,n`), and **`23`** at `d ≥ 3` (**`18/23`** with `V₁ = ī`, **`5/23`** with `V₁ = ā`, **`0`** with `ē`/`ū`).

Before minting `[UNCOINED: sing]` (or any further root), decide whether:

- **(a) Keep the `CV̄.CV` / `CV̄C` trochee template** as an explicit canon constraint (simpler prosody, uniform stem weight), or
- **(b) Open short-initial (`CV.CV` / `CVC`) or initial `ʃ-`/`ʔ-` stems** so vowel length and those onsets carry genuine lexical contrast.

### Assembled Draft HTR Surface Bundles (r1 `[I]` — 4/5 Slots Bridged, 1 Open)

Substitutes the `A1`, `A2`, and quarantined `draft_v2` stems from [broadcast-corpus-slice-draft.md](broadcast-corpus-slice-draft.md) into `#P1`, `#P3`, `#P4`, and `#E1` (schematics only: `L carrier \|\| H qualification`; word order inside `L`/`H` is not fixed). Boundary check across all four rows finds **0** internal or inter-word `C₁.C₁` contacts (`nēʔu-lāʃa` `u.l`, `nēʔu-lāʃa tūru` `a.t`, `sēri mēla` `i.m`, `¬nēʔu tūru lāʃa` `u.t`/`u.l`, `¬sēri kēn sīra mēla` `i.k`/`n.s`/`a.m`, `rēna-hāra` `a.h`, `tāl-mēla` `l.m`).

| ID | Target | `L` clarity / aperture `[I]` | Assembled HTR bundle `[I]` | `Δ` note |
|---|---|---|---|---|
| `#P1` | `rtd-imperial` | `direct: steady high-Q L; open` | `nēʔu-lāʃa tūru \|\| sēri mēla; tūru \|\| ∅[nūl]` | `3:2` → `∅` (Clause 2 single-voice) |
| `#P3` | `rtd-imperial` | `direct: steady high-Q L; open` | `¬nēʔu tūru lāʃa \|\| ¬sēri kēn sīra mēla` | Target `3:2` ↔ off-`2:1` ache *(audition open; HTR drops alternation; `Δ` left unset until mixed rule)* |
| `#P4` | `rtd-imperial` | `inferred: breathy shimmer L; open` | `rēna-hāra \|\| kēn; hāra \|\| ∅[nūl]` | Target `3:2` ↔ off-`2:1` ache *(audition open; currently unset)* → `∅` (Clause 2) |
| `#E1` | `rtd-imperial` baseline | `direct: warm low-pressure L; narrow muted` | `tāl-mēla [UNCOINED: sing] \|\| ∅[rūn]` | `∅` (single low voice; zero contempt toward `mēla`) |
