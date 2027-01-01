# Senhara sūri (`rtd-imperial`) Broadcast Commentary Corpus Slice (DRAFT r4)

Grounded in live broadcast feed lines from `GameCult/RustToDust:src/RustToDust.Core/Broadcast.cs` (`@bb80dc1`).
Reconciled against `GameCult/Weksa:settings/rust-to-dust/imperial/language-design.md` (DRAFT r2, reconciled 2026-12-30; both `#weksa` rulings admitted) and the interlingua rule (`rtd-imperial-aesthetic-reading-to-ontology`):

- **Neutral scene facts and speaker `stance` (felt-affect grades + `restraint` only, per `Slot::Stance`) belong in the packet; `evidentiality` belongs in predication features (`Slot::Predication`).**
- **Imperial ontology readings (register, appraisal, scale/finish/vulgarity/Dao-fit) belong strictly downstream in target projection, never in the packet.**
- **Layer split:** `Senhara` (`sēn` "painted scale/finish" + `hāra` "Dao, trodden way") and `Senhara sūri` (`sēn` + `hāra` + `sūri` "voices/speech") keep morpheme glosses strictly separate from approximate English cultural-translation handles (`"The Harmonious"` / `"Harmonious Speech"`).

> Status: Draft archived in repo (kept separate from `language-design.md` pending AquaSynth audition of the 12 `draft_v2` placeholder stems). Both 2026-12-30 `#weksa` rulings are admitted (`weksa-body:ruling:rtd-imperial-interval-stance-pathfit` and `weksa-body:ruling:rtd-imperial-species-name-talseri`); the 10-entry ontology seed draft is staged in [`ontology-draft.md`](ontology-draft.md). r4 appends assembled `[I]` HTR surface bundles (13 baseline utterances / 15 rows + 2 post-Section-B `ArenaScarLedger` motif rows `14a`/`14b` = 17 rows total) while preserving the strict 14-root-boundary audit in utterances `#1`–`#13` above Section B. See also [`live-match-broadcast-corpus.md`](live-match-broadcast-corpus.md) for live-match template observations from `rtd-nibu-vs-weksa-1`.

## Two-Channel + Interval Reference (ruled 2026-12-30; specific ratios `[I]`)

- **Low voice (`L`)**: core predication and evidentiality
- **High voice (`H`)**: standing and path-fit modifier (`∅` = bare-by-claim)
- **Interval (`L:H`)**: speaker stance
  - `2:1` pure = aligned / proper order
  - `3:2` or `4:3` = earnest friction / respect
  - `9:4`–`5:2` = awe lift
  - `~15:8` ache-rub = end-of-history ache *(audition open in `language-design.md` §3: `±17–27 ct` `3.6–6.9 Hz` slow shimmer vs. `~15:8` `22.5–27.5 Hz` semitone-off-octave rub)*
  - FM load-detuned clash = vulgar mismatch

## 14 Foundational Roots in Scope (`language-design.md` Section 5)

`hāra` (Dao / trodden way), `tāl` (stillness / comfort ache), `kēn` (real resistance / mastery from nothing), `kāl` (chosen constraint / voluntary limit), `sēn` (painted scale / completed finish), `sūri` (twin voice / speech), `sēri` (high-register filigree / decorative craft), `nūl` (bare, `high=∅`), `xūs` (FM-smeared vulgar overmatch / tourist excess), `sīra` (crude but alive), `mēla` (public spectacle staged for an audience), `rūn` (quiet unperformed living practice, `high=∅`), `lāʃa` / ASCII `lasha` (witnessing form / rendering an aesthetic verdict / the gallery's gaze), `tūru` (unfolded single-tract speaker / human contender).

Any lexical slot outside these 14 roots is marked `[UNCOINED: <gloss>]` rather than invented on the fly.

---

## 13 Baseline Broadcast-Commentary Utterances (10 `Broadcast.cs` + 3 Live-Match; 15 Surface Rows)

*(Note on `Packet (stance)`: uses `docs/interlingua-standard.md` seed felt-affect names — `anger`, `fear`, `sadness`, `joy`, `disgust`, `surprise`, `contempt`, `affection`, `shame` — plus `restraint`. Any non-seed imperial affect placeholder is tagged `[I]` per `dao-ontology.md` §5. Register and aesthetic appraisal stay exclusively in `Downstream ontology projection`.)*

### 1. `MatchStart` (Sion alpine ring)
- **Live English (`Broadcast.cs:166`)**: `"Imperial Broadcast opens the alpine ring over Sion. Twelve unvarnished rigs enter for the gallery's amusement."`
- **Packet (neutral facts)**: `{ event: match_open, location: sion_alpine_ring, participant_count: 12, participant_class: human_contender, exterior_finish: none, audience: ring_gallery }`
- **Packet (stance)**: `{ affect: { joy: low, sadness: low, longing_ache[I]: moderate }, restraint: high }`
- **Downstream ontology projection**: Ceremonial opening frames unpainted (`nūl`) single-tract entrants (`tūru`) as unmarked potential entering public spectacle (`mēla`) under the gallery's gaze (`lāʃa`).
- **Expected surface**:
  - `L`: `[UNCOINED: open/begin]` + `{Sion}` + `[UNCOINED: ring/arena]` + `mēla` (spectacle) / `lāʃa` (witnessed, live broadcast)
  - `H`: `nūl` (`high=∅` on entrants) contrasted with `sēn` / `sēri` (gallery finish) and `tūru` (single-tract entrants)
  - `L:H`: `2:1` pure on the opening clause, drifting toward `~15:8` ache-rub on the gallery's watching

### 2. `TouristPull`
- **Live English (`Broadcast.cs:171`)**: `"{who} fires on a gilded tourist — crude, lucrative, and deeply impolite."`
- **Packet (neutral facts)**: `{ event: weapon_fire, actor: contender, target: spectator_tier_tourist, target_state_before: neutral_display, stake: high_salvage_value }`
- **Packet (stance)**: `{ affect: { contempt: moderate, joy: low, surprise: low }, restraint: moderate }`
- **Downstream ontology projection**: Broadcast aside reads firing on an ornamented, non-engaging spectator as breached decorum — mixing crude living boldness (`sīra`) with jarring tourist excess / vulgar clash (`xūs`).
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: strike/fire]` + `[UNCOINED: gilded/spectator]` (witnessed)
  - `H`: `sīra` (crude but alive) sliding into `xūs` (vulgar overmatch / tourist excess) on the impoliteness tag
  - `L:H`: FM load-detuned clash briefly on the breach, snapped back to dry `3:2`

### 3. `ExemplarWakeup`
- **Live English (`Broadcast.cs:175`)**: `"An exemplar accepts the provocation of {who}. The gallery hushes."`
- **Packet (neutral facts)**: `{ event: engage_accepted, actor: spectator_tier_exemplar, provocateur: contender, crowd_delta: silence }`
- **Packet (stance)**: `{ affect: { surprise: moderate, affection: moderate, awe[I]: high }, restraint: maximum }`
- **Downstream ontology projection**: Solemn turn reads a finished master voluntarily stepping into friction (`kēn`) under chosen constraint (`kāl`) as a worthy test; the gallery holds its gaze (`lāʃa`) in stillness (`tāl`).
- **Expected surface**:
  - `L`: `[UNCOINED: exemplar]` + `[UNCOINED: accept/answer]` + `{who}` + `lāʃa` (gallery witness)
  - `H`: `kāl` (chosen constraint) paired with `kēn` (earnest friction)
  - `L:H`: `9:4`–`5:2` awe lift on the exemplar clause, dropping into `tāl` (held stillness) on the hush

### 4. `PatronClearance`
- **Live English (`Broadcast.cs:179`)**: `"{who} breaches the perimeter line; ring patrons take clearance to correct their posture."`
- **Packet (neutral facts)**: `{ event: boundary_breach, actor: contender, responder: spectator_tier_patron, action: defensive_clearance }`
- **Packet (stance)**: `{ affect: { contempt: moderate, disgust: low }, restraint: high }`
- **Downstream ontology projection**: Cool correction frames perimeter violation not as danger but as a posture error violating `kāl` (boundary/constraint) and lacking `sēn` (cultivated finish).
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: cross/breach]` + `[UNCOINED: boundary/perimeter]`; patrons `[UNCOINED: clear/adjust]`
  - `H`: `kāl` (rule/boundary) vs absent `sēn` (unformed posture)
  - `L:H`: `2:1` pure on the patron response (cool alignment; deliberately no heat)

### 5. `ChassisSwap`
- **Live English (`Broadcast.cs:183`)**: `"{who} sheds a ruin and mounts a {chassisName}. Vulgar improvisation, yet watchable."`
- **Packet (neutral facts)**: `{ event: chassis_replace, actor: contender, old_state: damaged_frame, new_item: chassisName, context: mid_match }`
- **Packet (stance)**: `{ affect: { disgust: low, contempt: low, affection: low }, restraint: moderate }`
- **Downstream ontology projection**: Wry commentary reads refitting on the fly as offending aesthetic continuity (`sēn`) and vulgar (`xūs`), yet unrefined-resourceful enough to hold live spectacle (`mēla`) and grit (`sīra` + `hāra`).
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: shed]` + `[UNCOINED: ruin]` / `[UNCOINED: mount]` + `{chassisName}` + `mēla` ("watchable" / spectacle)
  - `H`: `xūs` (vulgar improvisation) balanced by `sīra` (crude but alive)
  - `L:H`: brief load-detuned dip on "vulgar", resolving to `4:3` earnest friction on `mēla`

### 6. `QuickBolt`
- **Live English (`Broadcast.cs:187`)**: `"{who} quick-bolts {moduleName} onto {hardpoint} mid-run. Crude fieldcraft, live fire ready."`
- **Packet (neutral facts)**: `{ event: module_attach, actor: contender, item: moduleName, slot: hardpoint, timing: active_combat }`
- **Packet (stance)**: `{ affect: { affection: moderate, surprise: low }, restraint: moderate }`
- **Downstream ontology projection**: Brisk play-by-play reads unpolished hand-work under fire as effective improvisation — authentic `kēn` in motion and `sīra` grit, never workshop `sēri`.
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: fasten]` + `{moduleName}` + `{hardpoint}` (present-witnessed)
  - `H`: `sīra` (crude but alive) + `kēn` (mastery under friction)
  - `L:H`: `3:2` tight fifth (earnest friction, held clean)

### 7. `Overheat`
- **Live English (`Broadcast.cs:199`)**: `"{who} glows past the thermal plateau — the crowd admires the smoke."`
- **Packet (neutral facts)**: `{ event: thermal_threshold_exceeded, actor: contender, observable: visible_glow_and_smoke, crowd_reaction: admiration }`
- **Packet (stance)**: `{ affect: { joy: moderate, sadness: low, longing_ache[I]: moderate }, restraint: high }`
- **Downstream ontology projection**: Aesthetic appreciation reads heat exceeding restraint as cost made visible; the gallery's gaze (`lāʃa`) reads the smoke as proof of an unpadded hand (`hāra`).
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: pass/glow]` + `[UNCOINED: heat-limit]` + `lāʃa` (gallery gaze/admiration)
  - `H`: `tāl` (aching stillness) on the gallery's gaze, `rūn` (living practice) withheld/contrasted
  - `L:H`: `~15:8` ache-rub (admiring ache: the crowd sees the burn it avoids)

### 8. `Elimination` (by spectator)
- **Live English (`Broadcast.cs:205`)**: `"{killer} restores boundary decorum over {victim}. Order keeps its shine."`
- **Packet (neutral facts)**: `{ event: elimination, actor: killer, actor_class: spectator, target: victim, cause: boundary_enforcement }`
- **Packet (stance)**: `{ affect: { joy: low, contempt: low }, restraint: maximum }`
- **Downstream ontology projection**: Formal verdict frames spectator kills as order preserved — polishing and restoring finish (`sēn`), not combat triumph.
- **Expected surface**:
  - `L`: `{killer}` + `[UNCOINED: restore/keep]` + `[UNCOINED: boundary/perimeter]` + `{victim}`
  - `H`: `sēn` (finish/shine) + `sēri` (finished order)
  - `L:H`: locked `2:1` pure octave (unflinching alignment; zero beat)

### 9. `Elimination` (by contender)
- **Live English (`Broadcast.cs:206`)**: `"{killer} performs a decisive eviction on {victim}. The gallery notes the sincerity."`
- **Packet (neutral facts & predication features)**: `{ event: elimination, actor: killer, actor_class: contender, target: victim, actor_method: decisive, predication_features: { evidentiality: inferred } }`
- **Packet (stance)**: `{ affect: { affection: moderate, joy: low }, restraint: high }`
- **Downstream ontology projection**: Approving record reads contender-on-contender kills as sincere struggle; per `dao-ontology.md` §2 ("the performer's sincerity is not telemetry"), the commentator infers **`path-true`** fit from conduct alone (consuming predication-level `evidentiality: inferred`) while rendering an aesthetic verdict (`lāʃa`) recognizing `kēn` + `hāra`.
- **Expected surface**:
  - `L`: `{killer}` + `[UNCOINED: remove/evict]` + `{victim}` + `lāʃa` (`evidentiality: inferred`, verdict rendered)
  - `H`: `kēn` (mastery from nothing) + `hāra` (on the Dao)
  - `L:H`: `3:2` pure fifth held steady (earnest friction recognized)

### 10. `Victory`
- **Live English (`Broadcast.cs:212`)**: `"{who} outlasts the alpine ring / the dust and the gallery's patience. Broadcast closes with reluctant applause."`
- **Packet (neutral facts)**: `{ event: match_end, winner: who, arena: map_kind, audience_reaction: delayed_applause }`
- **Packet (stance)**: `{ affect: { sadness: moderate, affection: low, contempt: low, longing_ache[I]: high }, restraint: maximum }`
- **Downstream ontology projection**: Closing coda reads endurance without privilege as enduring-yet-unpolished; the gallery renders its reluctant verdict (`lāʃa`) closing the spectacle (`mēla`), carrying the sting of watching someone else walk `hāra`.
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: outlast/remain]` + `[UNCOINED: ring/arena]` / `[UNCOINED: dust]` + `mēla` / `lāʃa` (perfective close)
  - `H`: `hāra` (trodden way) against `tāl` (stillness/ache of the gallery)
  - `L:H`: `~15:8` ache-rub settling toward `2:1` only on the final note

### 11. `ConsumableApply` (live match `rtd-nibu-vs-weksa-1`)
- **Live English (`state_*.json`)**: `"{who} applies a Field Repair Patch (4s fast restore under fire)."` / `"{who} activates an Apex Nanokit (12s full restore, -25C cooling flush; pauses under fire)."`
- **Packet (neutral facts)**: `{ event: consumable_use, actor: contender, item_class: field_patch_or_nanokit, effect: restore_and_or_cooling_flush, interruptible_under_fire: true }`
- **Packet (stance)**: `{ affect: { affection: low, surprise: low }, restraint: moderate }`
- **Downstream ontology projection**: Brisk play-by-play reads field repair under live fire as sustaining form under pressure — pulling private maintenance (`rūn`, quiet unperformed practice) out into the broadcast ring (`mēla`). A fast patch under fire reads as gritty `sīra` + `kēn`; a full nanokit flush that *pauses under fire* reads as fragile `sēri` / borrowed comfort needing `kāl` (chosen cover/pause) to finish.
- **Expected surface**:
  - `L`: `{who}` + `[UNCOINED: mend/restore]` + `[UNCOINED: cooling-flush]` (optional, nanokit) + `lāʃa` (present-witnessed)
  - `H`: `rūn` (living maintenance dragged public) vs. `sīra` (patch under fire) or `sēri` (nanokit comfort)
  - `L:H`: `3:2` tight fifth for repair under fire; brief slackened `~15:8` if interrupted

### 12. `PatronSponsorship` (live match `rtd-nibu-vs-weksa-1`)
- **Live English (`state_*.json`)**: `"PATRON SPONSORSHIP — Gallery patrons drop {items} ahead of {who}!"`
- **Packet (neutral facts)**: `{ event: external_supply_drop, actor: gallery_patron, recipient: contender, items: dropped_items, location: ahead_of_recipient }`
- **Packet (stance)**: `{ affect: { affection: moderate, contempt: low, longing_ache[I]: moderate }, restraint: high }`
- **Downstream ontology projection**: Ceremonial interruption flags margin altered from outside: padded privilege (`tāl`) reaches into `kēn` (mastery from nothing) and hands the contender finished craft (`sēri` / `Copper Fin Radiator` / `Gold-Leaf Phase Radiator`). The gallery is caught between admiring the contender's grit and secretly softening the friction it came to watch — an **end-of-history contradiction** (`kēn` undercut by patron `xūs` if over-given).
- **Expected surface**:
  - `L`: `[UNCOINED: patron]` + `[UNCOINED: drop/bestow]` + `{items}` + `{who}` + `lāʃa` (broadcast announcement)
  - `H`: `sēri` (gifted finish) colliding with `kēn` (earned friction) and `tāl` (the gallery's aching intervention)
  - `L:H`: `~15:8` ache-rub with a faint FM load-detuned flicker on `{items}` (gift threatening to become `xūs`)

### 13. `ImperialSanction` & `ContestedDrop` (live match `rtd-nibu-vs-weksa-1`)
- **Live English (`state_*.json`)**: `"IMPERIAL SANCTION — Skirmisher Lumen-IV (Kestrel) claims an in-ring handicap duel against {who}!"` / `"CONTESTED DROP — Wave {n}: {pods} Heavy/Imperial pods ({kits} repair kits) and {redeployed} redeployed contender(s) inbound at the center ring!"`
- **Packet (neutral facts)**: `{ event: sanctioned_handicap_duel_or_wave_drop, actor: imperial_exemplar_or_broadcast, target: contender_or_center_ring, constraint: handicap_imposed_or_wave_ingress }`
- **Packet (stance)**: `{ affect: { joy: low, awe[I]: moderate }, restraint: maximum }`
- **Downstream ontology projection**: Solemn edict frames a structured ordeal. Unlike a tourist breach (`#2`), a sanctioned handicap duel is **voluntary `kāl` enforced downward** — an imperial actor wearing a deliberate limit to test a `tūru` contender cleanly before the gallery (`lāʃa`). A contested drop resets the ring's scarce margin, pulling `rūn` (repair kits) and returning contenders into shared `mēla` spectacle.
- **Expected surface**:
  - `L`: `[UNCOINED: sanction/claim]` + `{actor}` + `[UNCOINED: duel]` / `[UNCOINED: drop/wave]` + `{target}` + `lāʃa` (edict)
  - `H`: `kāl` (enforced constraint) + `sēn` (imperial standing) vs. `tūru` (human contender)
  - `L:H`: locked `2:1` pure octave on the edict, stepping to `9:4` awe lift only if the duel holds form

---

## Remaining Truly Uncoined Lexical Slots

Updated in r3 after recovering `mēla` and `lāʃa` (`81f2f0c`) and adding live-match utterances #11–#13 (`rtd-nibu-vs-weksa-1`):

| Domain | Slots still uncoined | Broadcast lines |
|---|---|---|
| **Arena / space** | `ring/arena`, `dust`, `boundary/perimeter`, `drop/wave` | 1, 4, 8, 10, 13 |
| **Participant tiers** | `gilded/spectator`, `patron`, `exemplar` | 2, 3, 4, 12 |
| **Broadcast actions** | `open/begin`, `accept/answer`, `restore/keep`, `remove/evict`, `outlast/remain`, `drop/bestow`, `sanction/claim` | 1, 3, 8, 9, 10, 12, 13 |
| **Combat / fieldcraft** | `strike/fire`, `cross/breach`, `clear/adjust`, `shed`, `ruin`, `mount`, `fasten`, `pass/glow`, `heat-limit`, `mend/restore`, `cooling-flush`, `duel` | 2, 4, 5, 6, 7, 11, 13 |

Note: Before coining new roots for these 26 slots, check whether Senhara sūri compounds existing roots (e.g., `kāl` for boundary/handicap, `lāʃa` for verdict-taking, `rūn` for field repair) rather than growing the lexicon redundantly.

---

## Compound-First Audit & Draft Root Placeholders (`[I]` — NOT yet canon)

Keeping the 14-root boundary strict in utterances #1–#13 above, this section partitions all 26 uncoined slots without double-counting: **7 slots** resolve strictly by compounding existing 14 roots (`A1`), **6 slots** resolve by hybrid compounds combining existing roots with Section B draft stems (`A2`), and the remaining **13 slots** are covered by **12 minimal HTR placeholder stems** in Section B (with `lūra` covering both `drop/bestow` and `shed`), all `[I]` pending approval and native twin-syrinx acoustic profiling (`weksa-body:ruling:rtd-imperial-interval-stance-pathfit` is now admitted; specific ratio/timbre values remain `[I]`).

### A1. Pure existing-root compounds (7 / 26 — zero new roots)

| Slot | Draft compound | Literal gloss / rationale | Broadcast lines |
|---|---|---|---|
| `boundary/perimeter` | `kāl-mēla` | spectacle's chosen limit / ring-line | 4, 8 |
| `gilded/spectator` | `sēri-lāʃa` (or `xūs-lāʃa` derogatory) | filigree-watcher / excess-watcher (Claimant tier) | 2 |
| `patron` | `tāl-lāʃa` *(HTR held geminate `/taːlːaːʃa/`, citation `/taːl.laː.ʃa/`; see `language-design.md` §2 `[I]`)* | stillness-watcher (padded privilege observing grit) | 4, 12 |
| `exemplar` | `kēn-sēn` | polish earned through real resistance | 3 |
| `restore/keep` | `sēn-kāl` | re-finish and hold the limit | 8 |
| `sanction/claim` | `lāʃa-kāl` | witnessed / decreed constraint | 13 |
| `duel` | `kāl-kēn` | constrained friction / symmetrical ordeal | 13 |

### A2. Hybrid compounds using Section B draft stems (6 / 26)

| Slot | Draft compound | Literal gloss / rationale | Broadcast lines |
|---|---|---|---|
| `clear/adjust` | `nēʔu-kāl` | take up / re-align to the limit | 4 |
| `mount` (chassis) | `nēʔu-sēn` | take on a new frame / finish | 5 |
| `heat-limit` | `kāl-hēsu` | thermal ceiling / heat constraint | 7 |
| `mend/restore` | `rūn` (`rūn-kīʔ` for field patch) | quiet living maintenance pulled into public view | 11 |
| `cooling-flush` | `tāl-hēsu` | stillness against heat (nanokit comfort flush) | 11 |
| `drop/wave` (noun) | `lūra-mēla` | falling ingress into the spectacle | 13 |

### B. Minimal draft new-root placeholders (`draft_v2`, 12 stems covering remaining 13 / 26 slots — strict HTR & de-crowded)

De-crowded from r3's initial `CV̄.Ca` set (which had 6 edit-distance-1 collisions and omitted `ʔ`/`ʃ`/`ʒ`/`m`). All 12 `draft_v2` stems strictly obey HTR `(C)V(C)` (`t k ʔ`, `s ʃ x h z ʒ`, `n m l r`, `a i u e` + long `ā ī ū ē`, codas `s n l ʔ` only — keeping `ʒūmi` and `kīʔ` so no `-m` coda exception is needed), cover `13/13` HTR consonants across the 26-stem set with `CVC` + `-i/-u/-a` diversity, and have **zero** length-stripped edit-distance ≤ 1 collisions against the 14 foundational roots, each other, or `Senhara` / `Senhara sūri` / `Talseri`. Native twin-syrinx profiles below are `[I]` sketches pending AquaSynth verification:

| HTR `[I]` | Slot(s) | Draft gloss | Sketch twin-syrinx gesture |
|---|---|---|---|
| **`zāla`** | `ring/arena` | curved ring / arena floor | symmetrical resonant chamber sweep, open→closed→open |
| **`ʒūmi`** | `dust` | dry grit / loose ash | low breathy grit rising into warm muted hum |
| **`tēʃi`** | `open/begin` | open / unseal / initiate | crisp valve-gate onset launching bright sustained aperture |
| **`nēʔu`** | `accept/answer` *(also stem for A2 `clear/adjust`, `mount`)* | receive / take up / meet | resonant low reception locking onto incoming pitch |
| **`kūʃa`** | `remove/evict` | cast out / sever / evict | sharp `k` cut followed by rapid downward sweep |
| **`lūra`** | `drop/bestow`, `shed` *(also stem for A2 `drop/wave`)* | release downward / let fall | smooth unforced falling contour (`l`→`r` glide) |
| **`rēna`** | `outlast/remain` | endure under wear *(vs. frictionless `tāl`)* | steady slightly rough low hold refusing to drop |
| **`tāʔi`** | `strike/fire` | strike / fire / loose a blow | percussive onset spike with crisp glottal check |
| **`xīl`** | `cross/breach` | cross over / breach a line | gliding turbulent shift crossing the resting midpoint |
| **`ʒēru`** | `ruin` | spent husk / fractured frame | buzzing uneven tone dropping to slack low-Q decay |
| **`kīʔ`** | `fasten` *(also stem for A2 `rūn-kīʔ`)* | lock / fasten / bolt together | hard onset snapping cleanly into sharp glottal lock |
| **`hēsu`** | `pass/glow` *(also stem for A2 `heat-limit`, `cooling-flush`)* | glow / vent / radiate heat-smoke | breathy bright high aperture thinning into smoke wash |

*Verification note:* Re-checked directly by script across all 26 stems (14 foundational + 12 `draft_v2`): `13/13` HTR consonants covered (`h k l m n r s t x z ʃ ʒ ʔ`), **0** length-stripped Levenshtein `<= 1` collisions involving any `draft_v2` stem or `Senhara`/`Talseri` (the only 3 `d <= 1` pairs are the foundational minimal pairs `tāl/kāl`, `kēn/sēn`, `sūri/sēri`). Densest `d == 2` neighbor is `lūra` (6 neighbors). Across the 26-stem set, 9 stems are coda-final (`tāl kēn kāl sēn nūl xūs rūn xīl kīʔ`) and 18 ordered two-stem compounds hit an identical `C₁.C₁` boundary (`l.l` × 8, `n.n` × 6, `s.s` × 4; `ʔ.ʔ` × 0 because no stem starts with `ʔ`). All 18 follow the `[I]` held boundary geminate rule in `language-design.md` §2 (`C₁.C₁ → [C₁ː]`, no degemination or epenthesis). None of these 12 `draft_v2` roots are promoted to `language-design.md` yet; they stay quarantined here as working placeholders pending AquaSynth audition and lexical promotion.

---

### Setting-Derived Motif Extension: `14a`/`14b` `[I]` (`ArenaScarLedger`)

Derived from `settings/rust-to-dust/battle-royale.md:24-32` (not `Broadcast.cs` or `rtd-nibu-vs-weksa-1`), placed **after Section B** so everything above Section B preserves the strict 14-root boundary. Uses only existing foundational roots, `A1`/`A2` compounds, and quarantined `draft_v2` stems (zero new roots or uncoined slots):

- **Setting anchor (`battle-royale.md:24-32`)**: Within a broadcast season, craters, blast scorches, and collapsed rubble stay stamped in Sion's valley floor from one broadcast to the next (`ArenaScarLedger`), so contenders fight across the wreckage of prior drops; between seasons, imperial restoration crews patch and rebuild Sion back to historical references like a maintained heritage set.
- **Packet (neutral facts)**:
  - **14a (`SeasonScarredFloor`)**: `{ event: season_scar_persistence, location: sion_alpine_ring, state: craters_rubble_retained, source: prior_drops }`
  - **14b (`SeasonRebuildFacade`)**: `{ event: season_arena_reset, location: sion_alpine_ring, action: patch_and_rebuild_to_reference, prior_scars_cleared: true }`
- **Packet (stance)**:
  - **14a**: `{ affect: { affection: low, sadness: low }, restraint: high }`
  - **14b**: `{ affect: { sadness: low, longing_ache[I]: moderate }, restraint: maximum }`
- **Downstream ontology projection**:
  - **14a** contrasts enduring wear (`rēna`) against smooth comfort (`tāl`): the valley floor holds the wreckage (`ʒēru`, `ʒūmi`) of prior drops (`lūra-mēla`) as an unvarnished `sīra` + `kēn` record under the gallery's gaze (`lāʃa`).
  - **14b** reads inter-season general restoration (`rūn`, `sēn-kāl` — not the patch-specific `rūn-kīʔ` in A2) as re-applying a heritage facade (`sēn sēri`) while erasing prior `kēn` (`¬kēn`).
- **Expected surface**:
  - **14a**: `L`: `{Sion}` + `zāla` + `rēna` + `ʒēru` + `ʒūmi` + `lūra-mēla` + `lāʃa`; `H`: `sīra; kēn`; `L:H`: `3:2` steady fifth.
  - **14b**: `L`: `{Sion}` + `zāla` + `rūn` + `sēn-kāl` + `lāʃa`; `H`: `sēn sēri; ¬kēn`; `L:H`: `2:1 → ~15:8` (pure ceremonial restoration drifting into end-of-history ache).

---

## Assembled Draft HTR Surface Bundles (r4 `[I]` — 13 Baseline Utterances / 15 Rows + 2 Motif Rows = 17 Rows)

Substitutes the `A1`, `A2`, and quarantined `draft_v2` stems into the 13 baseline broadcast lines (15 rows) plus the 2 `[I]` `ArenaScarLedger` motif rows (`14a`/`14b`, 17 rows total) so each utterance can be read aloud as a single linear HTR bundle (`L carrier || H qualification`, per `language-design.md` §2). Proper nouns, callsigns, and item names stay in `{...}` loan frames. Word order inside `L` and `H` is schematic only (`language-design.md` fixes no linear clause order). Clause boundaries use `;`, explicit `high=∅` (`opening=0`) uses `∅[nūl]`, absence/withholding uses `¬`, two-party opposition uses `vs.`, and `L` clarity/evidentiality is carried explicitly on the surface (`[direct: steady L]` default vs. `[inferred: breathy L]`).

| # | Utterance | `L` clarity / aperture `[I]` | Draft HTR surface (`L carrier \|\| H qualification`) `[I]` | `Δ` target `[I]` | Morpheme gloss |
|---|---|---|---|---|---|
| 1 | `MatchStart` | `[direct: steady L; open]` | `tēʃi {Sion} zāla mēla lāʃa \|\| sēn sēri; ∅[nūl] tūru` | `2:1; ∅ → ~15:8` | open {Sion} ring spectacle witness \|\| finish filigree; bare(`high=∅`) single-tract |
| 2 | `TouristPull` | `[direct: steady L]` | `{who} tāʔi sēri-lāʃa \|\| sīra; xūs` | `FM → 3:2` | {who} strike filigree-watcher \|\| crude-alive; vulgar-excess |
| 3 | `ExemplarWakeup` | `[direct: steady high-Q L]` | `kēn-sēn nēʔu {who} lāʃa \|\| kāl kēn; tāl` | `9:4–5:2 → ~15:8 (motionless high-Q)` | mastery-finish receive {who} witness \|\| constraint mastery; stillness |
| 4 | `PatronClearance` | `[direct: crisp L]` | `{who} xīl kāl-mēla; tāl-lāʃa nēʔu-kāl \|\| kāl; ¬sēn` | `2:1` | {who} breach limit-line; stillness-watcher align-to-limit \|\| constraint; absent-finish |
| 5 | `ChassisSwap` | `[direct: steady L]` | `{who} lūra ʒēru; nēʔu-sēn {chassisName} mēla \|\| xūs; sīra` | `FM → 4:3` | {who} shed ruin; take-finish {chassisName} spectacle \|\| excess; crude-alive |
| 6 | `QuickBolt` | `[direct: steady L]` | `{who} kīʔ {moduleName} {hardpoint} \|\| sīra kēn` | `3:2` | {who} fasten {moduleName} {hardpoint} *(direct witnessed)* \|\| crude-alive mastery |
| 7 | `Overheat` | `[direct: steady L]` | `{who} hēsu kāl-hēsu lāʃa \|\| tāl; ¬rūn` | `~15:8` | {who} glow heat-limit witness \|\| stillness; withheld living-practice |
| 8 | `Elimination` (spectator) | `[direct: steady high-Q L]` | `{killer} sēn-kāl kāl-mēla {victim} \|\| sēn sēri` | `2:1` | {killer} keep-limit limit-line {victim} \|\| finish filigree |
| 9 | `Elimination` (contender) | `[inferred: breathy L]` | `{killer} kūʃa {victim} lāʃa \|\| kēn hāra` | `3:2` | {killer} cast-out {victim} witness *(inferred)* \|\| mastery Way |
| 10 | `Victory` | `[direct: steady high-Q L]` | `{who} rēna (zāla / ʒūmi) mēla lāʃa \|\| hāra; tāl` | `~15:8 → 2:1` | {who} endure (ring / dust) spectacle witness \|\| Way; stillness |
| 11a | `ConsumableApply` (Patch) | `[direct: steady L]` | `{who} rūn-kīʔ lāʃa \|\| rūn; sīra` | `3:2` | {who} field-mend witness \|\| practice; crude-alive |
| 11b | `ConsumableApply` (Nanokit) | `[direct: steady L]` | `{who} rūn tāl-hēsu lāʃa \|\| rūn; sēri` | `3:2` (`~15:8` if interrupted) | {who} restore heat-stillness witness \|\| practice; filigree |
| 12 | `PatronSponsorship` | `[direct: steady L]` | `tāl-lāʃa lūra {items} {who} lāʃa \|\| sēri; kēn; tāl` | `~15:8 (+FM)` | stillness-watcher drop {items} {who} witness \|\| filigree; mastery; stillness |
| 13a | `ImperialSanction` | `[direct: steady high-Q L]` | `lāʃa-kāl {actor} kāl-kēn {target} lāʃa \|\| kāl sēn vs. tūru` | `2:1 (→ 9:4)` | decreed-limit {actor} constrained-duel {target} witness \|\| constraint finish vs. single-tract |
| 13b | `ContestedDrop` | `[direct: steady high-Q L]` | `lāʃa-kāl lūra-mēla {target} lāʃa \|\| rūn; mēla` | `2:1` | decreed-limit drop-wave {target} witness \|\| living-practice; spectacle |
| 14a | `SeasonScarredFloor` (`[I]` motif) | `[direct: steady L]` | `{Sion} zāla rēna ʒēru ʒūmi lūra-mēla lāʃa \|\| sīra; kēn` | `3:2` | {Sion} ring endure ruin dust drop-wave witness \|\| crude-alive; mastery |
| 14b | `SeasonRebuildFacade` (`[I]` motif) | `[direct: steady high-Q L]` | `{Sion} zāla rūn sēn-kāl lāʃa \|\| sēn sēri; ¬kēn` | `2:1 → ~15:8` | {Sion} ring restore keep-limit witness \|\| finish filigree; absent-mastery |

**Surface-audit notes (verified by script over all 17 rows: 15 baseline + 2 `[I]` `ArenaScarLedger` motif rows):**
- **Lexical coverage:** `13/14` foundational roots used (only `sūri` is unattested inside the broadcast lines, as it names the language itself); `12/12` `draft_v2` stems used with zero orphans.
- **Compound distribution & `Coda.Onset` junctions (all 17 rows):** All 13 `A1`/`A2` compounds appear in the assembled lines:
  - **Held geminate (`C₁.C₁ → [C₁ː]`):** `tāl-lāʃa` (`l.l` ×2, utterances `#4` and `#12`; `/taːlːaːʃa/`, citation `/taːl.laː.ʃa/`).
  - **Heterorganic transparent (`C₁.C₂`):** `l.h` (`kāl-hēsu`, `tāl-hēsu`), `l.k` (`kāl-kēn`), `l.m` (`kāl-mēla` ×2), `n.s` (`kēn-sēn`), `n.k` (`rūn-kīʔ`, `sēn-kāl` ×2 — casual human place drift `[ŋ.k]` noted in `language-design.md` §2).
  - **Open (`V.C`):** `lāʃa-kāl` ×2, `lūra-mēla` ×2, `nēʔu-kāl`, `nēʔu-sēn`, `sēri-lāʃa`.
  - **Glottal coda inside compounds:** `0` (`kīʔ` occurs compound-finally in `rūn-kīʔ`).
  - **Inter-word `C₁.C₁` schematic-order contacts:** `kēn-sēn nēʔu` (`n.n`, `#3`), `lāʃa-kāl lūra-mēla` (`l.l`, `#13b`), and `sēn-kāl lāʃa` (`l.l`, `#14b`) are contiguous within a single fluent span; `xūs; sīra` (`s.s`, `#5`) is separated by a `;` clause boundary and would only contact if realized unpaused. Note that linear word order is schematic only; any adjacent `C₁.C₁` pair in fluent HTR follows the same held-continuant edge behavior.
- **Productivity finding:** `kāl` ("chosen constraint / voluntary limit") appears in **6 of the 13** broadcast compounds (`kāl-mēla`, `kāl-hēsu`, `kāl-kēn`, `sēn-kāl`, `lāʃa-kāl`, `nēʔu-kāl`), making constraint the slice's dominant derivational hub.
- **Live-match specimen (#9):** From `rtd-nibu-vs-weksa-1` (`state_0010.json`), *"Weksa performs a decisive eviction on Thermal Otto. The gallery notes the sincerity."* renders schematically as `{Weksa} kūʃa {Thermal Otto} lāʃa || kēn hāra` (`[inferred: breathy L]`, `Δ = 3:2` steady fifth).

---

## Numeric Grade Calibration Against `ontology-draft.md` (r5)

`docs/interlingua-standard.md` defines `Grade` as integer permille `0..=1000` with no named qualitative labels. In the existing `en-US` and `ja-JP` threshold tests (`crates/weksa/tests/original_corpus.rs`, shared grid at `L1192`: `[None, 0, 300, 500, 599, 600, 700, 799, 800, 1000]`; `ja_seed_pairs_never_co_select` at `L1218-1252`; `en_us_seed_pairs_never_co_select` at `L1264-1295`; `scene_entries_never_co_select_in_a_layer` at `L1304-1367`), `600`/`599` is the tested threshold for `en-US:3,:5,:8` and `ja-JP:5,:7,:8`, whereas `ja-JP:3` (anger) fires at `700`/`699` (`L1225`, `L1241`) and `ja-JP:12` (intimacy) requires `700` (`L1355`). Those tests check rule thresholds rather than qualitative labels, and neither `750` nor `900` appears in `original_corpus.rs`.

Simulating the 13 baseline broadcast packet stances above against `ontology-draft.md` (r5, `:1–:10`; `14a`/`14b` sit outside this `#1–#13` matrix and fire `:1`, `:2`, `:3` only under `moderate=600`):

- **`low=300, moderate=500, high=700, maximum=900` (`[I]`):** `:1` and `:2` fire on `13/13`; `:3` fires on `9/13`; `:4`, `:5`, `:6`, and `:7` fire on **`0/13`**; `:8`, `:9`, and `:10` fire on `0/13` (Scene-gated).
- **`low=300, moderate=600, high=750, maximum=900` (draft `[I]` calibration chosen to cross the `600` floor):**
  - `:1`, `:2` (unconditional): `13/13`
  - `:3` (inverted restraint): `13/13`
  - `:4` (uncompensated anger smear): `0/13` (dry broadcast booth never loses its temper)
  - `:5` (restrained warmth, `3:2`/`4:3`): `#3 ExemplarWakeup`, `#6 QuickBolt`, `#9 Elimination (contender)`, `#12 PatronSponsorship`
  - `:6` (restrained sorrow, off-`2:1` `tāl`): `#10 Victory`
  - `:7` (restrained contempt, `2:1`): `#2 TouristPull`, `#4 PatronClearance`
  - `:8` (public verdict `lāʃa`): `0/13` (see split runtime contract below)
  - `:9`, `:10` (Scene-gated): `0/13` (no `Scene` document in qualitative packet sketches)
- **Live `Δ` contradictions under `moderate=600` vs. Expected surface / r4 table (3 clash classes, 5 clashes across 4 lines; #2 carries 2, split by owner):**
  1. **Quoted/mimetic `FM` on `H` (not speaker loss of control):** `#2 TouristPull` (brief `FM` flick) and `#5 ChassisSwap` (`:3` clean `Δ` lock vs. `FM → 4:3`). In both lines the broadcaster's *own* `L` stays `[direct: steady L]`; the brief `FM` flick quotes the *referent's* `xūs` vulgarity rather than violating `:3` speaker restraint. Flat utterance-level `Stance` rules cannot separate quoted referent texture from speaker loss of control (`:4`).
  2. **Settled-interval clash on `#2 TouristPull` (independent of quoted `FM`):** Under `moderate=600`, `#2` fires `:7` (dry `2:1` lock), whereas `#2`'s expected surface (`#2` Expected surface / assembled row) snaps back to dry `3:2` after the brief `FM` flick.
  3. **Unmodeled imperial affects (`awe[I]`, `longing_ache[I]`):** `#3 ExemplarWakeup` (`:5` `3:2`/`4:3` vs. `9:4–5:2 → ~15:8`) and `#12 PatronSponsorship` (`:5` `3:2`/`4:3` vs. `~15:8 (+FM)`). Neither `awe` nor `longing_ache` exists in `inventory.cc` rev 3.
- **Runtime contract gap for `:8` (public verdict `lāʃa`), split by owner:** `Packet` JSON (`docs/interlingua-standard.md:119-131`, V8 `L154`) has **no `Scene` slot** — placing `Scene.in_group` (`feature:21`) inside `Packet` JSON fails V8. `Scene` features live strictly in `SpeakerStateStore` (`crates/weksa/src/speaker.rs:4`) and enter `LoweringInput` via `LoweringInput::with_scene` (`crates/weksa/src/validate.rs:750-799`), which returns `SceneRead::NoAddressee` (`validate.rs:773-776`) unless `discourse.addressee` matches a relation in the `Scene` document. When promoting these 13 sketches to typed artifacts:
  - **(a) `Packet` JSON:** add `Discourse.certainty >= 800` (`feature:7`) and an explicit `discourse.addressee` referent (e.g. `ring_gallery`).
  - **(b) `SpeakerStateStore`:** record a `Scene` document with `feature:21 = Flag(false)` on the broadcaster → gallery relation, read via `LoweringInput::with_scene`.
