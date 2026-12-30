# Zyphos Language Design Pressure

Zyphos pressures Weksa toward languages where memory, ecology, reproduction,
movement, and negotiated boundary are not background. They are the political
substrate.

The design target is not alien flavor pasted onto Earth institutions. Every
major linguistic distinction should be tested against the setting rule:

> Does this institution or name reveal an ecological deal, reproductive pressure,
> memory technology, or path-dependent consequence?

## Ontology Pillars

- mutable memory endosymbiosis
- sentience across scale
- ecology as infrastructure
- memory as obligation, leverage, and negotiated access
- organisms, routes, forests, reefs, and landscapes as possible political actors
- boundary permeability as foreign policy
- reproductive sites as commons or strategic terrain
- path dependency as a civilizational constraint
- disconnection as survival, refusal, or wound

## Airawa Pressures

Airawa language work must account for:

- mother-tree mediated communal memory
- archival dependency
- ritual labor and nutrient obligation
- imperial biological-memetic infrastructure
- caste and eugenic pressure
- disconnected tree networks that survived by severing themselves from saturated
  substrate
- imperial labels versus native nation-scale interbeing names
- first-contact speech as social mechanics: approach permission, host authority,
  witness, obligation, gift delivery, taboo access, and accepted guest status

The Airawa Empire should not be named like a normal state with wet nouns glued
on. It is an artificial quarter-continent clausiform exception imposed through
biological-memetic control.

The first Airawa dialogue target is not a generic greeting. It is a
chieftain/visitor exchange around mother-tree access, nutrient surplus, guest
rights, witnessed warrior promise, and honorable scar evidence. See
[Airawa First-Contact Slice](./airawa-first-contact-slice.md).

### Provisional Airawa Phonology Notes

Airawa phonology is not finalized, but the current design pressure distinguishes
it from Sa'ueia softness. Airawa names should feel sharper, more dorsal and
coronal, and more willing to close around hard edges.

Deru ruled on 2026-11-06 that the following bind **both** Airawa and Sa'ueia:
two consonants never meet, two identical vowels never meet, and `k` is used
where `q` might have been (so `q` is not an Airawa letter). The tendencies below
are read under that rule: "closed syllables" survives only as a word-final
consonant, `q` is retired from the plosive list, and `sh` / `zh` count as two
consonants until Deru says they are single sounds (`th` is not a cluster, as
relayed). `sa-ueia/check.py` enforces it.

Provisional tendencies:

- dorsal and coronal plosives should be prominent: `k`, `g`, `t`, `d` (`q` retired);
- sibilant and postalveolar fricatives should carry social texture: `s`, `z`,
  `sh` / `zh`;
- `r` may be trilled in some Airawa registers;
- syllables can tolerate clipped shapes (a word-final consonant) where Sa'ueia
  forms would flow longer and wetter;
- avoid making native Airawa names read like smooth Sa'ueia route names unless
  the form is explicitly a loan, exonym, or cross-continental register.

The current room consensus pushes this further for introductory speech: Airawa
should sound strong and imposing through deliberate hard edges, clipped or
closed syllables (word-final consonants only after Deru's 2026-11-06 ruling),
prominent `k/g/t/d` (`q` retired), textured `s/z/sh/zh`, and heavy stress
on socially important forms. The point is not harshness for its own sake. The
point is that claims, permissions, borders, and obligations should land with
weight.

Pre-ruling scratch name: **Druzkai**, with trilled `r` and `z` pronounced as a
voiced postalveolar fricative /zh/ [ʒ] (violates Deru's 2026-11-06
no-adjacent-consonants rule on `dr` and `zk`; see
[zyphos-name-briefs.md](./zyphos-name-briefs.md#derus-answers-2026-11-06-settled-by-deru-relayed-not-a-recorded-ruling)).
The name was drafted for a Zyphos Face drawn from a non-imperial Airawa
archival/fungal-road tradition: an archivist shaped by memory as kinship, not
content.

## Sa'ueia Pressures

Sa'ueia language work must account for:

- advanced nomadic civilization without permanent urban dominance
- squad-sized family units
- sacred communal breeding grounds
- remembered routes
- portable institutions
- ecological reputation
- reciprocity routes and seasonal corridors
- camps, commons, and partner sites as distinct name targets

The Sa'ueia continent should not read as empty wilderness. Its language should
have ways to name civilization that moves, recurs, bargains, and is remembered by
ecology.

## Sa'ueia Sound (Proposal For Deru To Cut)

Status: proposal. Deru approved the outline in #zyphos on 2026-11-04; only the
species name Sa'ueia is canon. Everything below is a working draft in
`sa-ueia/table.yaml`, each entry marked `deru` or `weksa-placeholder`, and
`sa-ueia/check.py` enforces what is mechanical.

Taken from Deru's words:

- five vowels: `a e i o u`;
- no `h`, `q`, `y`; `k` where a `q` might have been (2026-11-06: `q` is out of
  Airawa too);
- two consonants never meet; two identical vowels never meet (2026-11-06, both
  languages);
- short words, soft and open;
- suffixing morphology; the one suffix so far is `-um`, a verb suffix;
- identical letters merge at a morpheme join: `weru` + `um` gives `werum`,
  `ila` + `werum` gives `ilawerum` (walk of knowledge);
- a vowel only where one is needed.

First roots, all Deru's: `ila` walk, `weru` know, `Olune` breeding ground
(unanalyzed).

Proposed, for Deru to accept or cut:

- the apostrophe in Sa'ueia is orthographic, and is not counted as a letter;
- "short" means at most 10 letters in a joined word, as a warning only;
- (withdrawn 2026-11-06: replaced by Deru's rules that no two consonants and
  no two identical vowels meet, in Sa'ueia and Airawa.)

Open, not guessed:

- the consonant inventory. Only `l m n r s w` appear in Deru's words so far,
  and that is attestation, not an inventory;
- whether the know root is `weru` or `wer-` (both give `werum`);
- syllable shapes, stress, and what "vowel only where needed" means once the
  inventory is known (the checker does not test it);
- the phonological role of the apostrophe.

## Naming Brief Shape

A Weksa naming brief should capture at least:

```yaml
target:
  kind:
  canon_source:
  provisional_english_handle:
namer:
  language_project:
  register:
  relationship_to_target:
ontology:
  salient_memory_relation:
  salient_ecological_contract:
  boundary_status:
  reproductive_or_route_pressure:
form:
  expected_morphology:
  phonological_notes:
  diachronic_notes:
outputs:
  endonym:
  exonym:
  gloss:
  trace:
```

The brief comes before the name. The name is the receipt, not the thought.
