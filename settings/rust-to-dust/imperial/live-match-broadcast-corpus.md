# Rust to Dust Live Match Broadcast Corpus (`rtd-nibu-vs-weksa-1`)

Observed in the live two-seat competitive HAMR match `rtd-nibu-vs-weksa-1` (desert, seed 42, `t=0`..`143.7s`), read from `/hamr/rtd-nibu-vs-weksa-1/weksa/state_0000.json`..`state_0019.json`. Contenders: Weksa (`actor 1`, Jackal), Nibu (`actor 0`, Jackal), plus AI contenders.

> Status: Raw English-feed field corpus `[E: observed live match]`. Both 2026-12-30 `#weksa` rulings are now admitted (`weksa-body:ruling:rtd-imperial-interval-stance-pathfit`, `weksa-body:ruling:rtd-imperial-species-name-talseri`); kept here as raw field evidence alongside `broadcast-corpus-slice-draft.md`.

## Alignment With Queued `Broadcast.cs` Slice (13-utterance draft)

Cross-referenced against [`broadcast-corpus-slice-draft.md`](broadcast-corpus-slice-draft.md) (10 `Broadcast.cs` + 3 live-match lines).

| Live family | Match in `Broadcast.cs` slice? | Live template observed |
|---|---|---|
| Overheat | Yes (#7 `Overheat`) | `<X> glows past the thermal plateau — the crowd admires the smoke.` |
| Chassis swap | Yes (#5 `ChassisSwap`) | `<X> sheds a ruin and mounts a <Chassis>. Vulgar improvisation, yet watchable.` |
| Fieldcraft mount | Yes (#6 `QuickBolt`) | `<X> quick-bolts <Item> onto <slot> mid-run. Crude fieldcraft, live fire ready.` |
| Elimination (contender) | Yes (#9 `Elimination`, contender) | `<X> performs a decisive eviction on <Y>. The gallery notes the sincerity.` |
| Repair / cooling | **Added in r3 (#11 `ConsumableApply`)** | `<X> applies a Field Repair Patch (4s fast restore under fire).` / `<X> activates an Apex Nanokit (12s full restore, -25C cooling flush; pauses under fire).` |
| Patron sponsorship | **Added in r3 (#12 `PatronSponsorship`)** | `PATRON SPONSORSHIP — Gallery patrons drop <Items> ahead of <X>!` |
| Imperial Sanction & Contested Drop | **Added in r3 (#13 `ImperialSanction` & `ContestedDrop`)** | `IMPERIAL SANCTION — Skirmisher Lumen-IV (Kestrel) claims an in-ring handicap duel against <X>!` / `CONTESTED DROP — Wave 1: 10 Heavy/Imperial pods (2 repair kits) and 6 redeployed contender(s) inbound at the center ring!` |

## Exact Live Instances & Slots Observed

- **Overheat:** note em-dash in live game template (`rtd-site` lore avoids em-dashes).
- **Chassis swap bug:** `mounts a Ironclad` observed verbatim in `state_0016.json` (missing `an` article before vowel-initial chassis name; fixed on `RustToDust` `main` `0220ce6e`).
- **Fieldcraft slots seen:** `bed mount`, `rear radiator bay`, `right radiator bay`, `right arm`.
- **Elimination (contender):**
  - `state_0005.json`: `Nibu performs a decisive eviction on Anvil Kors. The gallery notes the sincerity.`
  - `state_0010.json`: `Weksa performs a decisive eviction on Thermal Otto. The gallery notes the sincerity.`
  - `state_0016.json`: `Anvil Kors performs a decisive eviction on Nibu. The gallery notes the sincerity.` (post-Wave-1 redeploy!)
- **Patron sponsorship items seen:** `Copper Fin Radiator`, `Copper Fin Radiator + Field Repair Patch`, `Gold-Leaf Phase Radiator + Field Repair Patch`.

## Notes for `Senhara sūri`

- **Named Imperial actor:** `Skirmisher Lumen-IV (Kestrel)` uses a Latinate callsign in the English broadcast feed, contrasting with `Senhara` endonym register.
- **High-status vs. vulgar register split is baked into the live feed:**
  - *vulgar improvisation, yet watchable* / *crude fieldcraft* -> candidate for brief FM load-detuned clash against steady low-voice predication.
  - *the gallery notes the sincerity* -> `evidentiality: inferred` / path-true appraisal, never hard telemetry (per `dao-ontology.md` §2).
  - *glows past the thermal plateau — the crowd admires the smoke* -> aestheticized heat load; privilege admiring struggle from behind the railing.
- **English-feed semantic domains added in `broadcast-corpus-slice-draft.md` r3/r4:** mid-combat consumables (`#11 ConsumableApply`: `patch`/`flush`), patron gifts (`#12 PatronSponsorship`: `drop`/`sponsor` — interesting clash with `kēn` "mastery from nothing"), and sanctioned handicap duels (`#13 ImperialSanction` & `ContestedDrop`: `handicap`/`sanction` — voluntary `kāl` constraint enforced from above). Next non-broadcast expansion lives in `panel-and-pub-corpus-slice-draft.md`.
