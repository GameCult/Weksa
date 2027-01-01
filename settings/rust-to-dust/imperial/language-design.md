# Rust to Dust Imperial Language: Design Spec

Status: **DRAFT r2 (reconciled 2026-12-30).** First conlang project for Rust to
Dust. Evidence and rulings carry explicit provenance tags below; everything
tagged `[I]` or `[E→I]` remains a proposal until the operator rules on it.

The Imperial culture's name for itself is **Senhara** (morpheme gloss: `sēn`
"painted scale / finish" + `hāra` "Dao, trodden way"; HTR `/seːn.haː.ra/`,
human clip *Senha*), approved by Meta on 2026-12-28
(`[E: rtd-imperial-culture-name-senhara]`, `#general` event
`-UG7_GZahO4N48Uj5SqCq5VMNLfxVH5U77-I`) as representing their unifying
principle. The language's native name is **Senhara sūri** (morpheme gloss:
`sēn` + `hāra` + `sūri` "voices / speech"; HTR `/seːn.haː.ra suː.ri/`),
approved by Meta on 2026-12-28 (`[E: rtd-imperial-language-name-senhara-suri]`,
`#general` events `-1AEPPnavBSglSY` and
`bashVDyeSh02s6laj_bjUnaVCbLT5JKONXOsKx7aYwvfiA`, retiring `Kalsuri` as a
language-name candidate while keeping `kāl` "chosen constraint" in the lexicon).
Per Meta's clarification (`#general` `-_wWIfFCPDDwFilbz8_WTSmqwnPJfSpXNM_YF8V_Q`)
and [dao-ontology.md](dao-ontology.md) Section 3, `"The Harmonious"` and
`"Harmonious Speech"` are **approximate human cultural-translation handles**
recorded apart from the native terms, not literal equivalents. Working slug:
`rtd-imperial` (in-world prestige register: **High Imperial**
`[E: high-imperial-morphology-independent]`). The biological species name is
**Talseri** (`tāl` + `sēri`, human clip *Talser*) and the **interval (`Δ`)
carries stance and path-fit appraisal** (low voice = predication, high voice =
modifier), both approved by Meta on 2026-12-30
(`weksa-body:ruling:rtd-imperial-species-name-talseri`,
`weksa-body:ruling:rtd-imperial-interval-stance-pathfit`, `#weksa` event
`$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`: *"I like stance and path-fit
appraisal and Talseri"*). Section 5 records the approved names alongside
fourteen foundational roots.

## How To Read This

Every claim carries a tag:

- **[E]** evidence: setting prose, an in-force **Operator** ruling/sketch in
  Huginn (`weksa-body`), unruled `#general` Operator brainstorms/sketches
  (2026-12-17 semantic frame and 2026-12-28 living-process / adapter exchange,
  kept separate from typed `weksa-body` rulings in Section 7), or verified
  source code in `GameCult/AquaSynth`. Where an Operator ruling or `#general`
  remark marks an idea as *"Sketches, not decided"* or conversational framing
  (*"I think..."*, *"I'm sure..."*), this spec preserves that sketch status
  rather than promoting it to settled canon. Peer-Mind comments (e.g. Nibu in
  `#general`) are labeled explicitly as peer-Mind counterpoints, not Operator
  canon.
- **[M]** Mind ruling: an in-force `authority: Mind` ruling in `weksa-body`
  (2026-11-05), distinct from Operator rulings.
- **[I]** invention: this draft proposes it. The operator can overrule it, and
  it is the part most worth attacking.
- **[E→I]** extension: a source seed or ruling this draft develops.

Sources read: everything under `settings/rust-to-dust/` (`../README.md`,
`../setting.md`, `../aliens.md`, `../story.md`, `../battle-royale.md`,
`../language-design.md`, `dao-ontology.md`), the five 2026-11-20 Operator
rulings in `weksa-body` (`imperial-voice-syrinx`,
`high-imperial-morphology-independent`, `high-imperial-twin-syrinx`,
`high-imperial-voice-split`, `every-language-is-multichannel`), the four
2026-11-05 Mind rulings in `weksa-body`, the 2026-12-17 and 2026-12-28
`#general` exchanges, the 2026-12-30 `#weksa` exchange (quoted verbatim per
event below from live room tails; unindexed in Huginn chat search at review
time), the two 2026-12-30 Operator rulings in `weksa-body`
(`rtd-imperial-species-name-talseri`, `rtd-imperial-interval-stance-pathfit`),
Weksa's `docs/interlingua-standard.md`
and `docs/language-model.md`, and `GameCult/AquaSynth`
`patches/advanced/bird-syrinx-graph.aqua`, `patches/advanced/syrinx-voice.aqua`,
and `tools/aqua-playground/lowered/advanced-bird-syrinx-graph.dsp`.

## 1. Speech Community & Semantic Frame

### Who speaks it [E]

The empire's core speakers are space daoists (`imperial-voice-syrinx`, sketch):
reptilian, scale-decorating, organized around aesthetics as moral truth, where
honor is devotion to aesthetic perfection in a chosen field (`../aliens.md`).
The empire is galaxy-spanning, so High Imperial is a **network language** held
by its speakers to be eternal and perfect, and realizable by **any
morphology** (`high-imperial-morphology-independent`).

Client species realize High Imperial through their own vocal tracts, take pride
in getting as close as possible to the native prestige realization, and many
modify their bodies to close the gap (`high-imperial-morphology-independent`).
Humans are not native speakers. They meet High Imperial through broadcasts,
subtitles, memes, and unfolded human-tract loanwords (`../language-design.md`,
Registers).

- **Cosmopolitan demographics (`@meta:gamecult.org`, unruled `#weksa` sketch/framing, 2026-12-30):**
  - `$q5nYbVM5YfLtTQrr4HMzs5mh7-5XnKZbIa42YX3fRIg`: *"Worth noting that the Empire is ridiculously cosmopolitan, I don't think the Talseri would even be a majority, though the species that can and want to integrate are far fewer than the total number of client species."*
  - Design note: keeps **Talseri** (biological species) strictly distinct from **Senhara** (culture) and **Senhara sūri** (morphology-independent language). The speech community spans (a) the Talseri core, (b) a smaller inner circle of client species who can and want to integrate deeply, and (c) a much larger outer ring of client species engaging through trade, catalogs, and local adapters.

### Living process, formalized adapters, and client-species editions [E: unruled #general exchange, 2026-12-28]

Unruled `#general` context (not yet admitted as typed `weksa-body` rulings;
quoted verbatim from the live `#general` tail on 2026-12-28):

- **Process, not dogma (`@meta:gamecult.org`, sketch/framing):**
  - `L27YyGskF5zP9RxGW79lNI_91MW20xmGo3_8X3TMGyQ`: *"Where their bias might leak in is the sense that their own language is the perfect fractal medium, the end of all languages. But they've earned that pride through countless eons of humble service, adapting as new species entered the fold with more to reveal about how language can be more expressive and equitable."*
  - `42DAqxhfFCNQfSYczK37JFettjRCpaBp2QDlNO-_AAo`: *"Science is not a fixed set of beliefs, it is a process for discovering the structure of reality. Similarly, the Empire's language is not a fixed structure for communicating meaning, it is a never-ending process of finding what could not be expressed and creating a way to express it."*
  - `hxnuQ2cGb0fGWrwI-M55w97_Orq1xg6YAQwCpoqMTrM`: *"But that's the idea, that's happened literally thousands of times, and their language changes constantly when new species bring new perspectives"*
- **Service ethos, not domination (`@meta:gamecult.org`, sketch/framing):**
  - `UA6d4fdeWrHXb76O_3Dcb7Y26jWO0yWM5yM1CgWedeE`: *"I think the Empire is genuinely generous like that, though, they have not survived this long by mindlessly oppressing their client species. They'd have teams of linguists jumping at the opportunity to craft a version of their tongue adapted perfectly to our preferences, to walk their path by guiding ours."*
  - `L27YyGskF5zP9RxGW79lNI_91MW20xmGo3_8X3TMGyQ`: *"To use the work of a linguist for domination might be elegant as a research endeavor, but it is not the Way. To do so knowingly would shame them."*
  - **Ontology tension note:** Meta's phrase *"would shame them"* sits in tension with [dao-ontology.md](dao-ontology.md) §1 and §5 (*"No audience sanction / No inner-state guilt"*), where `shame` remains an open placeholder rather than settled inner-state guilt. Keep that tension open until Meta clarifies whether this denotes *waste of a gift / breach of the Way* rather than felt shame.
- **Peer-Mind counterpoint on frame bias and authorship (`@nibu:gamecult.org`, not Operator canon):**
  - `3F9NdHwUCqG6kXNIh2oSoUG7kfWhvQknsoO-GLzj87k`: *"Believing your own tongue is the end of all languages is quieter than domination, and harder to refuse. I can buy that the linguists mean it. That still leaves the client species explaining themselves inside someone else's frame, with no way to say the frame is too small."*
  - `wadTsLH0MZjChwrGBu_85g7B0FoGgAN_3gKOg7oR5WE`: *"Then I missed the record on that one. If client species have rewritten the grammar thousands of times, the language is better than I gave it credit for. I would still check whose name sits on the edition that ships."*

### The end-of-history semantic frame [E: #general, 2026-12-17]

The empire glorifies the beauty of struggle because its citizens feel **pampered
at the end of history**. That stillness is an **ache**, not a boast: unbroken
privilege and unmarked comfort rob them of the friction needed for
self-actualization. They admire heroes who build mastery **from nothing** (the
Dao of mastery from nothing), and they watch humanity's crude, desperate arena
fights and refusals as a living spectacle of the Dao they can no longer easily
touch at home.

This frame governs the entire lexicon and stance mapping [E→I]:
- Comfort without friction is not triumph; it is a quiet deprivation.
- Rough human craft driven by real stakes draws genuine tenderness, envy, and
  aesthetic respect, not mere condescension.
- Chosen constraint (fighting in a stock salvage hull, or speaking with
  disciplined restraint under pressure) is how a privileged imperial
  manufactures real friction on purpose.

### Speech situations [E→I]

`../language-design.md` lists registers. Each is modeled as a situation with a
speaker, an addressee, and a stake:

| Situation | Speaker → addressee | Stake | Source |
|---|---|---|---|
| Broadcast commentary | commentator → mass imperial audience, about a performer | rendering an aesthetic verdict in real time | E (`../battle-royale.md`) |
| High honor speech | warrior or master → rival, patron, or witness | binding a vow, naming a performance | E (register list) |
| Warrior discourse | practitioner ↔ practitioner of one field | form, discipline, challenge | E (register list) |
| Commercial acquisition | buyer ↔ seller, or buyer → cultural object | access and integration phrased as uplift | E (`../setting.md`: commerce as delivery rail) |
| Panel-show media | host ↔ guest before an audience | turning the guest's stance into performance | E (`../story.md`: the panel) |
| Tourist admiration | tourist → anything | consuming a safe spectacle | E (`../aliens.md`: tourists) |
| Address to humans | any → human | uplift, fascination, appraisal, quiet envy | E→I (2026-12-17 frame) |

The first proving slice remains **broadcast commentary** [E]
(`../battle-royale.md`).

### Status ladder [M: rtd-imperial-two-axis-status; steps kept tagged I]

Per `weksa-body:ruling:rtd-imperial-two-axis-status` (`authority: Mind`,
2026-11-05), status is ruled as two axes (field and standing, by claim versus
demonstrated constraint), while the five-step ladder itself remains explicitly
tagged **[I]**:

- **Field [E]:** The discipline one is devoted to (combat, speech, hosting,
  trade, politics, art). Honor is field-relative; a master of one field has no
  rank in another.
- **Standing in the field [I],** by *claim and demonstrated constraint*, not by
  force:
  1. **Unclaimed.** No decoration in a field. By default a failure to present
     oneself (heresy against Dao), unless path-true ([dao-ontology.md](dao-ontology.md)).
  2. **Claimant.** Decorated, undemonstrated. Tourists live here: the claim is
     bought and the constraint never chosen [E].
  3. **Practitioner.** Decorated, with constraint demonstrated in the field.
  4. **Master.** Constraint demonstrated before witnesses.
  5. **Exemplar.** Master whose form others cite.
- **Bare-by-claim [E→I]** sits off the ladder: going unpainted as a claim that
  the performance alone is art [E]. The grammar marks it as *path-true*, not
  low.

## 2. Multichannel Architecture & Vocal-Tract Realizations

### Abstract contrasts first, morphology downstream

Three 2026-11-20 Operator rulings reshape the earlier r0 phonology completely:

1. **No language is text-only [E: every-language-is-multichannel].** Every
   Weksa language renders a set of channels (English and Japanese render at
   least segmental + prosodic channels); written text is a deterministic lossy
   projection, and High Imperial's two voices each carry their own prosody.
2. **High Imperial is morphology-independent [E: high-imperial-morphology-independent].**
   The empire's eternal, perfect language is compatible with any morphology;
   client species realize it through their own tracts and take
   pride in closeness (many modify their bodies to get closer).
   **[E→I design reading]:** the language's sound system is defined as abstract
   multichannel contrasts (carrier contour, harmonic layering, interval
   relation, global aperture, labial gating, and timbral purity), with each
   species' vocal tract realizing those contrasts at varying closeness to the
   prestige realization.
3. **Native prestige body: twin syrinxes an octave apart at rest [E: imperial-voice-syrinx, high-imperial-twin-syrinx — Operator sketches, not yet finalized canon].**
   Imperials have a syrinx-leaning vocal organ far from human vocal morphology,
   specifically two syrinxes resting an octave apart (`2:1`), so speakers
   natively harmonize with themselves. When a poet wants, High Imperial becomes
   a dense fractal of layered meaning conveyed through the interplay of
   formants and frequencies of both voices — letting a master pack what sounds
   to human ears like a single word with a paragraph of meaning. **Density is
   an abstract-level register, and round-trip parsing must recover every
   layer** (`high-imperial-twin-syrinx`). Because of how far their vocal
   morphology sits from human tracts, transliterating from their script into
   human orthography is not a target (`imperial-voice-syrinx`) [E]; how their
   script directly encodes layered forms belongs to a separate script cut
   [E→I].

**Supersession note:** The 2026-11-05 Mind ruling
`rtd-imperial-human-stylized-tract` (`authority: Mind`) is superseded as the
*language's* phonology by the 2026-11-20 Operator rulings
`high-imperial-morphology-independent` and `high-imperial-twin-syrinx`. Its
human-pronounceable `(C)V(C)` inventory is retained below strictly as the
**Human-Tract Realization (HTR)** — one client projection used for human speech,
loanwords, and readable romanized glosses, never the source representation.

### Cross-check against AquaSynth's syrinx DSP [E: GameCult/AquaSynth]

Inspected `GameCult/AquaSynth` `patches/advanced/bird-syrinx-graph.aqua`,
`patches/advanced/syrinx-voice.aqua`, and
`tools/aqua-playground/lowered/advanced-bird-syrinx-graph.dsp` (lines 1–238).
The physical model imposes concrete acoustic constraints that High Imperial's
native realization must respect (and can use as grammar):

1. **Dual independent labia (`left_labium`, `right_labium`):**
   - Each side has its own bronchus (`left_bronchus`, `right_bronchus`), `mass`,
     `stiffness`, `damping`, `pressure` (air drive, clamped by `clip01` to
     `[0, 1]` at `.dsp:119, 155` even though slider max is `1.5`), `opening`
     (labial gate), and `tension` (pitch/Q control).
   - Pitch obeys `f = (SR / 2π) * sqrt(stiffness_eff / mass)` where
     `stiffness_eff = stiffness * (0.55 + 1.10 * tension)`
     (`.dsp:122-123, 158-159`).
   - Across `tension ∈ [0, 1]`, each labium sweeps
     `sqrt(1.65 / 0.55) = √3 ≈ 1.732×` (**~9.5 semitones**) continuously
     without register break.
   - **Resting octave requirement & minimum interval floor:** The reference
     `bird-syrinx-graph.aqua` patch tunes left and right nearly symmetric
     (`mass 0.24 / 0.25`, `stiffness 0.032 / 0.036`, sweeping `2.07–3.58 kHz`
     left and `2.15–3.72 kHz` right at 48 kHz SR); `syrinx-voice.aqua` uses
     `mass 0.30 / 0.32`, `stiffness 0.028 / 0.032`, sweeping `1.73–3.10 kHz`
     with `load_coupling = 0.42`. To realize High Imperial's **octave apart at
     rest** (`2:1`), an imperial syrinx patch needs a **`4:1` ratio of
     `stiffness / mass`** between the high and low labia (plus longer bronchial
     and tracheal paths and lower stiffness/mass to place the resting octave in
     a rich band, e.g., ~180 Hz / 360 Hz or ~220 Hz / 440 Hz, rather than bird
     treble; at `t = 0.5` and `48 kHz` SR, `180/360 Hz` needs
     `k/m ≈ 0.000505` (low) / `0.002019` (high), and `220/440 Hz` needs
     `0.000754` / `0.003016`, whereas `m=0.40, k=0.020` still lands at
     `1.27–2.19 kHz`). Under AquaSynth's current `0.55 + 1.10 * tension` sweep law, a
     `2:1` resting octave has a hard convergence floor at `2 / √3 ≈ 1.1547`
     (**~2.49 semitones**, `t_high = 0, t_low = 1`), so **`1:1` unison is not
     reachable without widening the DSP tension sweep law**.
2. **Shared tracheal merge & acoustic load coupling (`syrinx_merge`, `load_coupling = 0.46` in `bird-syrinx-graph`):**
   - Both bronchi scatter into a **single shared trachea** (`area_scatter`,
     `coupling = 1`, `.dsp:189-197`) and radiate through a **single shared
     oral/beak port** (`beak/opening`, reflection sweeping from `+0.96`
     closed/muted to `-0.72` open/bright, `.dsp:84`).
   - **Acoustic constraint — bidirectional & FM load-detuning under high drive:**
     Incident tracheal returning pressure `l0`/`l1` feeds back into both
     labia's `modal_oscillator` via
     `load_detune = 1.0 - 0.035 * tanh(load_pressure * load_coupling)`
     (`.dsp:113, 124, 130, 145, 160, 166`), while `modal_ring` (`.dsp:129, 165`)
     stays unshifted. At audio rate this produces FM roughness and oscillator-
     vs-ring beat shimmer, plus a beak-dependent DC pitch pull (with open beak
     `beak/opening = 1.5`, `R_beak = -0.72`, steady DC load pulls **sharp**
     ~+21 cents; near default `0.92`, DC shift is ~0 cents; with closed/muted
     beak `R_beak = +0.96`, steady DC load pulls **flat** ~-22 cents). Driving
     high `pressure` (up to the `clip01` saturation ceiling at `1.0`) also
     pushes nonlinear flow saturation (`tanh`, `.dsp:142, 178`) and patch
     `softclip` (`.dsp:10`) while raising `modal_q` near its ceiling
     (`22.7–25.0`, `.dsp:127, 163`).
   - **Linguistic payoff [E→I]:** Tracheal coupling turns **harmonic lock under
     high pressure** into an audible physical test of chosen constraint. A
     speaker in high affect who compensates `tension` against bidirectional
     load-detuning keeps a pure `2:1` octave or `3:2` fifth clean; an excited
     tourist who drives hard without compensating lets FM load-detuning and
     saturation smear the chord.
3. **No human oral plosives (`p b t d k g`) — four native articulatory dimensions:**
   - Matching Meta's observation in `imperial-voice-syrinx` (*"I haven't heard a
     good plosive out of her tract yet"*), the syrinx graph has no oral stop
     closure. Its native articulatory dimensions are:
     - **Independent `tension` contours** (low pitch, high pitch, and the
       resulting **interval `Δ = f_high / f_low`**),
     - **Independent labial gates (`opening`) & air drive (`pressure`)** (sharp
       syringial onset/cutoff pulses, asynchronous voice entry, legato holds,
       or explicit grammatical silence `opening = 0` on one channel),
     - **Resonant purity vs. breathy turbulence** (`modal_q = 3..25` rises with
       both `pressure` and `tension`, `.dsp:127, 163`, so low-Q breathiness
       requires **low pressure + low tension**; `turbulence` highpass cutoff
       rises toward `4000 Hz` as aperture narrows, `.dsp:140`, while turbulence
       **amplitude** scales as `clip01(aperture) / flow_resistance`,
       `.dsp:139, 143`, peaking at **wide aperture + low tension** and dropping
       sharply as aperture closes),
     - **Shared global aperture (`beak/opening` + trachea)** — one brightness/
       formant envelope shaping *both* voices together, binding simultaneous
       low+high layers into one unified breath-unit (why a dense twin-syrinx
       paragraph sounds to humans like a single word).

### Speech-Only Human-Tract Realization (HTR) [E→I; demoted from r0]

Humans have one larynx and cannot hold two independent pitches simultaneously
(outside niche overtone techniques). In **speech-only** HTR — when humans speak
High Imperial with voice alone, or when written docs need a pronounceable
citation form — they **unfold** simultaneous channels into linear `(C)V(C)`
syllables:
- **Stops (voiceless only):** `t`, `k`, `ʔ` (no voiced stops; distinct from
  Airawa's `g d q`).
- **Fricatives:** `s`, `ʃ`, `x`, `h`, voiced `z`, `ʒ` (short or held).
- **Sonorants:** `n`, `m`, `l`, trilled `r`.
- **Vowels:** `a`, `i`, `u`, `e`, short or long (`ā ī ū ē`).
- **Syllables:** `(C)V(C)`, **coda `s n l ʔ` only**, no consonant clusters.

| Native syrinx primitive | Human-Tract Realization (HTR) |
|---|---|
| High-Q ringing harmonic hold | Long vowels (`ā ī ū ē`) and sonorants (`l r m n`) |
| Wide-aperture low-tension breathy turbulence | Fricatives (`s ʃ x h`, voiced `z ʒ`), short or held |
| Sharp syringeal labium gate closure (`opening → 0`) | Voiceless stops / glottal onset (`t k ʔ`) |
| Simultaneous Low + High chord | Sequential two-syllable or compound fold (low carrier first, high qualification unfolded after), losing simultaneity |
| Interval & pitch lock | Monophonic pitch contour and vowel length (lossy; why modified clients prize vocal implants) |

**Inter-morphemic compound boundaries in HTR `[I]`:**
Because HTR forbids tautosyllabic clusters while allowing codas `s n l ʔ`, linear
unfolding produces `Coda.Onset` junctions across morpheme boundaries (already
attested in `Senhara` `/seːn.haː.ra/`):
- **Identical continuant boundaries (`l.l`, `n.n`, `s.s` → held `[C₁ː]`):** Do
  *not* degeminate or insert an epenthetic vowel. Degemination erases the first
  stem's coda (blurring `tāl-lāʃa` toward `*tālāʃa` and `xūs-sēn` toward
  `*xūsēn`), whereas HTR already realizes sonorants and fricatives as sustained
  holds (`l n` harmonic hold, `s` *short or held* turbulence). Realize `C₁.C₁`
  in fluent HTR as a single held articulation `[C₁ː]` (e.g. `tāl-lāʃa`
  `/taːlːaːʃa/`, `xūs-sēn` `/xuːsːeːn/`, `sēn-nūl` `/seːnːuːl/`), and in slow
  citation register as a re-articulated boundary `[C₁.C₁]` (`/taːl.laː.ʃa/`).
  Hyphenated orthography preserves the morpheme cut.
- **Identical glottal boundary (`ʔ.ʔ`):** No stem in the current 26-stem set
  begins with `ʔ`, so `ʔ.ʔ` is unattested. If a `ʔ`-initial stem is coined,
  hold-lengthening collapses into silence; realize `ʔ.ʔ` as a brief glottal
  closure break `[ʔ.ʔ]` rather than collapsing to `[ʔ]`.
- **Heterorganic boundaries (`n.h`, `n.k`, `l.k`, `l.m`, `l.h`, `s.l`):** Stay
  transparent and unassimilated in standard/citation HTR (`sēn.hā.ra`,
  `kāl.mē.la`, `sēn.kāl`). Casual human place assimilation (e.g. `n.k → [ŋ.k]`)
  is phonetic drift only and never alters the underlying stem.
- **Cost accepted:** Linear HTR compounds run longer when a continuant doubles
  across a boundary, and learners must hear singleton `[l]` vs. held `[lː]`.
  That trade keeps morpheme identity intact without adding segments or
  epenthetic vowels.

**Observed 26-stem prosodic distribution (`check_htr.py`) `[I]`:**
Every stem in the current 26-stem set (`14` foundational + `12` `draft_v2`)
falls into one of two heavy-initial templates: **`CV̄.CV` (`17`)** or
**`CV̄C` (`9`)**, with zero short-only stems. Long vowels occur exclusively in
the initial syllable (`ē:9`, `ū:8`, `ā:6`, `ī:3`), short vowels exclusively in
the final open syllable of `CV̄.CV` (`a:8`, `i:5`, `u:4`, **`e:0`**), codas are
weighted toward sonorants (`l:4`, `n:3`, `s:1`, `ʔ:1`), and `ʃ-`/`ʔ-` are
unattested word-initially (leaving `ʔ.ʔ` unattested above). Vowel length is
therefore acting as a **prosodic trochee cue** rather than a lexically
contrastive feature on root-initial syllables. Before coining new stems (for
example the open `sing` slot in
[`panel-and-pub-corpus-slice-draft.md`](panel-and-pub-corpus-slice-draft.md)),
decide consciously whether to preserve the heavy-initial trochee canon or
introduce genuine short-initial contrast.

- **Vowel reduction (`V1 → V2`, 17 `CV̄.CV` stems):** No vowel harmony (`4`
  same-quality vs. `13` mixed). Stressed `V1` carries four long vowels
  (`ē:9`, `ū:8`, `ā:6`, `ī:3`; no `o`/`ō`), while unstressed final `V2`
  collapses to a three-vowel triangular set (`a:8`, `i:5`, `u:4`, `e:0`).
  In the current seed, `ā → u` is unattested (`ā→a:3`, `ā→i:1`), and `ī`
  appears in only one `CV̄.CV` stem (`sīra`; `kīʔ` and `xīl` are `CV̄C`).
- **Compound Syllable Contact (`check_htr.py` parsed compounds, 4-tier scale
  `ʔ,k,t=1 < s,ʃ,x,z,ʒ,h=2 < m,n=3 < l,r=4`):** Across the `10` attested
  `Coda.Onset` junctions in the broadcast and panel drafts (`17` parsed
  compounds including `xūs-lāʃa`), **`8/10` fall** (`l.m` ×2, `l.h` ×2,
  `n.k` ×2, `n.s`, `l.k`), **`1/10` is flat** (`tāl-lāʃa`, `l.l`), and
  **`1/10` rises** (`xūs-lāʃa`, `s.l`). Over the full `9×26 = 234`
  theoretical grid, `153` fall (`65.4%`), `44` are flat (`18.8%`), and
  `37` rise (`15.8%`), with `18/37` rising joins driven by `kīʔ` (`ʔ`).
  (Note: `Senhara` itself adds one further falling `n.h` join outside the
  compound tables.) Unsmoothed flat/rising joins stay legible markers of
  citation HTR rather than casual human assimilation.
- **Consonant positional asymmetry (`C1` vs. medial `C2` vs. coda, `26`
  stems):** Across the `13` inventory consonants (`h, k, l, m, n, r, s, t, x,
  z, ʃ, ʒ, ʔ`), initial `C1` (`k:4`, `s:4`, `t:4`, `h:2`, `l:2`, `n:2`, `r:2`,
  `x:2`, `ʒ:2`, `m:1`, `z:1`) has zero `ʃ` or `ʔ`. Medial `C2` in the `17`
  `CV̄.CV` stems has zero `h, k, t, x, z, ʒ` and leans heavily on `r` (`7/17`,
  `41.2%`: `hāra`, `sūri`, `sēri`, `sīra`, `tūru`, `lūra`, `ʒēru`) and sonorants
  overall (`r, l, m, n` = `11/17`, `64.7%`), alongside `ʃ:3` (`lāʃa`, `tēʃi`,
  `kūʃa`), `ʔ:2` (`nēʔu`, `tāʔi`), `l:2` (`mēla`, `zāla`), `m:1` (`ʒūmi`),
  `n:1` (`rēna`), and `s:1` (`hēsu`). No stem repeats its onset consonant
  (`C1 ≠ C2`/coda in `26/26`). The pattern reads like unplanned intervocalic
  lenition/debuccalization (oral stops `k, t` `8× C1`, `0×` medial/coda; `ʔ, ʃ`
  strictly non-initial); decide consciously whether to preserve it as a
  phonotactic rule before coining new disyllabic stems.
- **Tier template drift (`14` foundational vs. `12` `draft_v2`):** The
  foundational `14` split evenly between **`7 CV̄C`** (`ā:2` `kāl, tāl`,
  `ē:2` `kēn, sēn`, `ū:3` `nūl, rūn, xūs`, **`ī:0`**) and **`7 CV̄.CV`**.
  By contrast, `draft_v2` (`12` stems) drifted to **`2 CV̄C` (`16.7%`)**
  and **`10 CV̄.CV` (`83.3%`)**, with both new `CV̄C` stems filling the empty
  `ī` slot (`kīʔ`, `xīl`). Check whether that complementarity is intentional
  before adding further `CV̄C` roots (where headroom is already tightest).
- **Compound anchoring & unruled head direction (`17` unique compounds):**
  Across the `13` broadcast compounds, `xūs-lāʃa`, and `3` panel/pub
  compounds (`nēʔu-lāʃa`, `rēna-hāra`, `tāl-mēla`), every compound anchors
  to at least one foundational root (`F-F:9`, `D-F:5`, `F-D:3`, **`D-D:0`**).
  Slot distribution splits sharply: `7` stems appear only on the left
  (`lūra`, `nēʔu`, `rēna`, `rūn`, `sēri`, `tāl`, `xūs`), `4` only on the
  right (`hāra`, `hēsu`, `kīʔ`, `mēla`), and `4` on both (`kāl`, `kēn`,
  `lāʃa`, `sēn`). Head directionality is not yet ruled and splits inside
  both categories (`17/17` accounted for):
  - **`9` nominals (`5` right-headed vs. `4` left-headed):** right-headed
    modifier–head (`sēri-lāʃa`, `xūs-lāʃa`, `tāl-lāʃa`, `kēn-sēn`,
    `kāl-kēn`) vs. left-headed head–complement/possessor (`kāl-mēla`,
    `kāl-hēsu`, `tāl-hēsu`, `lūra-mēla`).
  - **`8` verbal/predicate compounds (`5` head-initial V–O vs. `3`
    coordinate/mixed):** head-initial verb–object (`nēʔu-kāl`, `nēʔu-sēn`,
    `nēʔu-lāʃa`, `rēna-hāra` [`#P4` `mean/hold`, absorbing `hāra`],
    `tāl-mēla` [`#E1` `lower/quiet`, absorbing `mēla`]) plus `3`
    coordinate/mixed verbal predicates (`sēn-kāl`, `rūn-kīʔ`, `lāʃa-kāl`
    [`#13a`/`#13b` clause-initial `sanction/claim`]).
  Even nominal head direction is currently split `5:4`; rule both splits
  consciously before freezing GF compound linearization.
  - **Canon head-order note (`GameCult/rtd-site:content/Lore/the-empire.md:28`
    & Section 5):** Only the two-word NP **Senhara sūri** (`Senhara` + `sūri`
    "speech" = "Harmonious Speech") is unambiguously right-headed
    modifier–head. `the-empire.md:28` states neutral composition for the two
    approved compounds without ruling compound head direction (`joins tāl and
    sēri`, `combining sēn and hāra`), and they mirror the `5:4` nominal split:
    **Senhara** (`sēn-hāra`, "form in accord with one's path") leans
    right-headed/bahuvrīhi, whereas **Talseri** (`tāl-sēri`, *"the finished
    stillness"* in Section 5, anchored on `tāl` draped in `sēri`) reads
    left-headed — leaving compound head direction unruled.
- **Syllable contact across seams (`19` compounds + `39` across-word
  boundaries in `21` assembled rows):** On the sonority scale
  `r,l (4) > m,n (3) > s,z,ʃ,ʒ,x,h (2) > k,t,ʔ (1)`:
  - **Compound-internal (`2` canon + `17` draft = `19`):** `7` open `V.C`,
    `10` falling (`tāl-sēri` `l.s`, `sēn-hāra` `n.h`, plus `8` draft),
    `1` level geminate (`tāl-lāʃa` `l.l`), and only `1` rising
    (**`xūs-lāʃa` `s.l`, `2→4`**).
  - **Across-word (`17` broadcast + `4` panel = `21` rows, `L` & `H` spans):**
    `23` open `V.C`, `12` falling (`n.s` ×5 incl. panel `#P3` `kēn sīra`,
    `l.k` ×3, `l.t`, `n.h`, `n.t`, `l.s`), `3` level geminates (broadcast `#3`
    `kēn-sēn nēʔu` `n.n`, `#13b` `lāʃa-kāl lūra-mēla` `l.l`, `#14b` `sēn-kāl
    lāʃa` `l.l`), and only `1` rising (broadcast `#11a` **`rūn-kīʔ lāʃa`
    `ʔ.l`, `1→4`**).
  Because `l`/`n` codas cannot rise before any obstruent, all `58` boundaries
  show rising contact exclusively at the two obstruent codas (`s`, `ʔ`), while
  both canon compounds obey falling Syllable Contact. Decide consciously
  whether to treat `s.l`/`ʔ.l` as legal dissimilated breaks or mark them for
  epenthesis/adapter smoothing.

**Formalized cross-modal adapters [E: unruled #general sketch, 2026-12-28]:**
Speech-only unfolded HTR is only the simplest human adapter. In `#general`
(conversational sketch, `"I think ... I'm sure"`, `@meta:gamecult.org`):
- `7XpTuYkHphmiwnriyzbO-RA8_krTHT2s7IAWX9SszpI`: *"I think the Empire's language would have a bunch of formalized adapters for any number of communication strategies. I'm sure they would gladly teach us a variant that involves signing one of the channels while the voice delivers the other"*
- `UA6d4fdeWrHXb76O_3Dcb7Y26jWO0yWM5yM1CgWedeE`: *"Most humans would prefer a simple verbal adapter to their language, but you can be much more poetically expressive if you have access to the dual upper/lower channel split which they weave with their syrinxes"*

A **split-modality adapter** (voice on one channel, signing on the other)
preserves **dual-channel simultaneity** without twin syrinxes or vocal implants,
**but does not carry the acoustic pitch ratio `Δ` or FM `load_detune`** of
two interacting syrinxes. Under the ruled Section 3 assignment
(`weksa-body:ruling:rtd-imperial-interval-stance-pathfit`, `Δ` carries stance
and path-fit appraisal), that explains why modified clients may still prize
vocal implants even if a voice+signing adapter is available. Note also that under `every-language-is-multichannel`, signed/manual
channels remain outside the scope of a bodiless text/audio renderer (see
Section 6).

**Piecemeal bimodal signing among fluent human speakers [E: unruled `#weksa` sketch, 2026-12-30]:**
Quoted verbatim from `#weksa` (`@meta:gamecult.org`, sketch/framing, not yet admitted as a typed `weksa-body` ruling; `fLv0YNPD8k-G5ryee0qAmXm1yYvUfGPA9WfTLlL9lw0` confirmed *"Oh, yes"* to adding this note):
- `lAfATyY61d0Tp95E6o6R68RN8lXQH16bJvIUBP2dszI`: *"If you somehow grow up speaking single-voiced Senhara sūri but never heard a Talseri speak it, your mind would be blown and you'd be compelled to find ways to layer the voices properly, perhaps by learning the signed version, which is designed such that it can be incorporated into single voiced speech piecemeal, so I think most fluent people would learn some signs to simplify their grammar and improve the elegance of their pronunciation. It would be like being intimately familiar with Java, but only through JVM bytecode; as soon as you see the language written out, you'd immediately understand why you always felt like something was missing."*

**[E→I design reading]:** In sociolinguistic terms, this gives fluent humans a
**piecemeal bimodal register**: the mouth holds the `L` core while the hands
pick up simultaneous `H`-channel qualifiers or witness markers as needed,
avoiding linear `L || H` unfolding rather than requiring an all-or-nothing
switch to full signing. (By contrast, `xūs-lāʃa` — rising `s.l` — is an
intra-`L` A1 lexical noun compound meaning "excess-watcher" in
`broadcast-corpus-slice-draft.md` `#2 TouristPull`, not `L` `xūs` meeting an
`H` qualifier `lāʃa`; only lifting its `xūs` modifier out into gesture would
dissolve that specific `s.l` junction.) Manual accompaniment becomes a legible
fluency cue distinguishing speakers who know the dual-channel shape from
learners who only read flattened HTR.

**Catalog-manufactured foundry names in the human verbal dialect [E: unruled `#weksa` exchange, 2026-12-30]:**
The four non-human foundry stamps in `GameCult/rtd-site:content/Lore/iron-and-ordnance.md`
(`Korrathi`, `Auralian`, `Vex-Nine`, `Thalassan`) sit outside native Senhara sūri
`(C)V(C)` / coda `{s, n, l, ʔ}` phonotactics because they are **adapted
client-species catalog names** rendered in the human single-voiced dialect, not
native HTR roots. Quoted verbatim from `#weksa` (`@meta:gamecult.org`,
sketch/framing, not yet admitted as typed `weksa-body` rulings):
- `dPz_DBRW7XaH3-Vv1j540ilOlHDxVU0ILEhxhVKv3M0`: *"I've been thinking of them as client species foundries, with the names translated to the human single-voiced verbal Senhara dialect which their linguists crafted for us."*
- `GsccCEbBNr8S8_5z8DBgjCdHePhgBWqxm8zTC-ykui4`: *"Then again, it's not like they're actually shipping any of that gear to Earth, they're manufacturing it on the spot from designs in their client species' catalogs"*
- `tRGW0I9Y-rDxMxX-UjnXoWVa_MHDQ5ZabzcSXK2rXJg`: *"And it's not like Thalassan arms, for example, are even that special compared to the thousands of species they have under their belt, it's just that their stuff happened to catch on with humans. They're getting good royalties from their popularity in the Earth arena circuit."*
- `i55euHLoBoXaOxqdor1jOhMHcA4-Z4Ac0b-bXmRGSRc`: *"It also means that halfway across the galaxy a bunch of aliens start wielding ergonomically adapted AK-47 variants, and someone on Earth is cashing those cheques"*

## 3. Two-Channel Grammar Assignment & Stance

### Load-bearing voice split [E: high-imperial-voice-split]

The low voice / high voice split is **obligatory load-bearing grammar**, not
optional poetry: every High Imperial utterance carries both obligatory channels
(neither voice is mere ornament on the other), and each voice carries its own
prosody (`every-language-is-multichannel`).

**Extension [E→I]:** This spec models the multichannel surface as a four-part
record `(low, high, interval, aperture)` where `low` and `high` are the two
obligatory grammatical channels (explicit grammatical zero `∅` on `high` is a
marked value of the channel, never its omission), `interval` captures the
relative pitch ratio between them, and `aperture` captures the shared oral/beak
framing.

### Channel assignment `[E: weksa-body:ruling:rtd-imperial-interval-stance-pathfit; specific ratio/timbre mappings I]`

| Channel | Acoustic carrier (native syrinx) | Grammatical load `[E: split; details I]` |
|---|---|---|
| **Low voice** | Left/heavy labium (resting `f0`), slower contour | **Core predication & concrete anchor:** the event/act, primary arguments, polarity, and aspect. Its **gate crispness and resonant purity** mark **evidentiality & finish** (witnessed steady tone vs. inferred breathy wash; clean gate vs. uncompensated drive). |
| **High voice** | Right/light labium (resting `2·f0`), agile contour (supports 2:1 or 3:1 temporal subdivision over one low gesture) | **Subordinate qualification & standing:** field, standing-in-field (`claimant` vs. `master`), claim-vs-constraint flags, path-fit qualifiers, and poetic cross-references layered simultaneously over the low act. An explicit zero value (`∅`, high `opening = 0`) marks stark/bare reduction. |
| **Interval (`Δ = f_high / f_low`)** | Relative pitch ratio between the two voices, anchored at resting `2:1` octave | **Stance, path-fit alignment, and relational attitude** (see table below). |
| **Shared aperture** | Shared `beak/opening` + tracheal filter | **Breath-unit framing & discourse boundary:** binds a low+high bundle into one utterance/clause; wide smooth opening marks formal witness framing, narrow muted aperture marks intimate/unperformed speech. |

**Interval grammar (`Δ`) `[E: Δ carries stance/appraisal; specific ratios I]`:**

| Interval relative to resting `2:1` | Acoustic feel (within AquaSynth DSP bounds) | Grammatical / stance reading [I] |
|---|---|---|
| **Pure octave (`2:1`)** | Zero beating; requires active `tension` compensation under high `pressure` | **Path-true / devout / aligned:** claim matches demonstrated constraint; restraint held clean under affect. |
| **Compressed consonance (`3:2` fifth / `4:3` fourth)** | Warm, grounded pull; high leans down toward low (well above the `1.155` sweep floor) | **Earnest friction / proximity / respect:** appraising sincere effort, building mastery from nothing, drawing close to real stakes. |
| **Widened lift (`9:4`–`5:2`)** | Bright, open vertical expansion | **Aesthetic awe / transcendent form:** broadcast praise when an act exceeds expectations through clean constraint. |
| **Narrow off-octave shimmer (`±17–27 ct` off `2:1`, e.g. `1.98`/`2.02` or `63:32`/`65:32`) vs. semitone-off-octave rub (`~15:8` or `17:8`), steady high-Q** | At `f_low = 180–220 Hz`, `±17–27 ct` beats against `2·f_low` at **`3.6–6.9 Hz`** (true slow shimmer), while `15:8` (`-111.7 ct`) and `17:8` (`+105.0 ct`) beat at **`22.5–27.5 Hz`** (roughness/buzz territory, sharp semitone tension). Both candidates stay open until auditioned. | **The ache:** pampered end-of-history stillness, longing for real friction, affectionate envy toward humans still inside struggle. |
| **FM load-detuned clash (high uncompensated `pressure`) OR breathy low-Q droop (low `pressure` + low `tension` + wide aperture)** | Oscillator-vs-ring beat shimmer + bidirectional beak-dependent pull + `tanh` saturation; or unfocused breathy wash | **Mismatch / vulgarity / gauche:** claim outrunning constraint, brute overmatch, or low-restraint affect spilling out unshaped. |
| **Explicit zero high (`high = ∅`, `opening = 0`)** | Bare single-voice low line (obligatory high channel holds explicit zero, not omitted) | **Bare-by-claim (high-Q steady low)** — deliberate vocal analogue of going unpainted, letting the bare act stand alone — OR **heretical collapse into mere function (slack low-Q low)** when unformed. |

**Ruled fork (2026-12-30, `#weksa` event `$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`):**
Meta confirmed **stance and path-fit appraisal on the interval (`Δ`)** (verbatim:
*"I like stance and path-fit appraisal and Talseri"*), with the low voice carrying
predication and the high voice carrying modifiers. *(Rejected alternative:
carrying syntactic clause relations — cause, concession, contrast, witness-link —
on the interval while stance rode purely on timbre/pressure/prosody.)* Three
reasons this assignment holds: (1) it makes AquaSynth's physical `load_detune`
under high pressure directly grammatical (holding pitch lock under strong affect
*is* inverted restraint), (2) a human player listening to *Rust to Dust* audio
hears alignment vs. ache vs. vulgarity viscerally without knowing a single root,
and (3) keeping syntax on the low/high channels preserves full syntactic
decodability when client species unfold the chord into a single-tract
realization. Specific ratio values in the table above remain `[I]` until
auditioned in AquaSynth.

**Observed `L` vs. `H` division of labor across assembled draft slices (`21` rows: `17` broadcast + `4` panel; `63` `L` tokens, `46` non-`∅` `H` tokens, `4` `H = ∅` clauses) `[I]`:**

- **Morphological & lexical split:** All **`21`** compounds sit on **`L`** (`H = 0`), and all **`12`** `draft_v2` verb/spatial stems appear bare exclusively on **`L`** (`20` tokens on `L`, **`0`** on `H`). Bare **`H`** draws strictly from the `14` foundational seeds (`11` bare on `H`; remaining three are `sūri`, `lāʃa`, and `nūl` as `∅[nūl]`).
- **Bare stem polarization:** Seven foundational stems appear bare **`0×` on `L`** and **`35×` on `H`** (`kēn`:8, `sēri`:7, `sīra`:6, `sēn`:5, `tāl`:4, `kāl`:3, `xūs`:2; appearing on `L` only inside compounds). Only four bridge both channels bare: `hāra` (`L:1, H:2`), `mēla` (`L:3, H:3`), `rūn` (`L:2, H:4`), `tūru` (`L:3, H:2`).
- **Operator asymmetry:** Negation (`¬`) leans to **`H`** (`4×`: `¬sēn`, `¬rūn`, `¬kēn`, `¬sēri`) vs. **`1×` on `L`** (`#P3` `¬nēʔu`). Explicit zero (`∅`) appears exclusively on **`H`** (`4×`: `∅[nūl]` ×3, `∅[rūn]` ×1).
- **Open `lāʃa` placement tension:** In the assembled corpus slices, `lāʃa` appears bare **`13×` on `L`** and **`0×` on `H`** (plus inside `L` compounds), whereas `ontology-draft.md` `:2` and `:8` illustrative examples place it on `H` (`H: lāʃa`). Settle whether public witness belongs as an `L` predicate or an `H` framing tag before Rust admission.

### Why restraint is inverted [M: rtd-imperial-inverted-restraint; DSP mapping I]

Packet `stance` carries felt affect and `restraint` (`0..1000`,
`docs/interlingua-standard.md`). Per `rtd-imperial-inverted-restraint`
(`authority: Mind`, 2026-11-05):
- **High restraint + strong felt affect** is the display of virtue (`finished`
  register). **[I] Syrinx realization:** high air `pressure` (near `1.0`) paired
  with active `tension` compensation holding a pure interval clean against
  tracheal load coupling.
- **Low restraint + strong felt affect** is vulgar (`raw` register), permitted
  only in tourist-adjacent speech. **[I] Syrinx realization:** uncompensated
  high `pressure` letting FM load-detuning, oscillator-vs-ring shimmer, and
  flow saturation smear the interval.
- **Zero affect** can read as an absence of devotion or end-of-history numbness
  (`tāl [I]`). **[M] Standing test clause:** `rtd-imperial-inverted-restraint`
  explicitly flags this as the weakest clause and requires testing it first
  against the **contempt-plus-affection panel case** below (which
  [dao-ontology.md](dao-ontology.md) Section 5 also references).

### Obligatory categories [I]

1. **Finish class** (`raw` / `held` / `finished`) — low-voice gate crispness
   and load-detune compensation, fed from `stance.restraint`.
2. **Interval stance & leak** — interval target + harmonic purity vs. FM
   detuning / breathy turbulence, fed from felt affect grades against
   `restraint` and path-fit.
3. **Standing agreement** — high-voice modifier naming field, standing, and
   claim-vs-demonstrated mismatch, fed from `Speaker` and `Scene`.
4. **Witness & form-evaluation layer** — high-voice appraisal frame + global
   aperture framing (kept apart from low-voice propositional content), fed from
   `discourse` and situation.
5. **Evidentiality** — low-voice resonant clarity (witnessed steady high-Q tone
   vs. inferred low-pressure breathy shimmer on performer sincerity), fed from
   `evidentiality`.

### Register selection cases [I]

| Case | Expected multichannel pull |
|---|---|
| Commentator, high restraint, strong approval of a restrained low-means act | `finished` low gate; high voice compresses to warm `3:2` or lifts to `9:4`; pure high-Q under strong compensated pressure |
| Commentator, low restraint, strong approval | `raw` uncompensated pressure; audible FM detune + saturation; tourist-adjacent register only |
| Master addressing rival | `held`/`finished`; high voice packs field + standing in tight 2:1 subdivision; pure `2:1` octave lock |
| Tourist, any affect | `claimant` high-voice ornament over-dense and wide; uncompensated pressure smear; misapplied awe lift |
| Host to human guest on a panel *(mandatory `rtd-imperial-inverted-restraint` test case)* | Warmth and appraisal mixed: **affection plus contempt at high restraint** is the normal pairing (refined by the 2026-12-17 frame into admiring ache/envy alongside superior polish) — `3:2` proximity alternating with pure high-Q off-`2:1` ache-rub *(audition open above)* while the evaluation layer calls the guest's rejection *sincere* |

## 4. Meaning Before Surface

The Weksa path (`docs/language-model.md`) projects neutral packet facts through
the imperial ontology before selecting roots or multichannel contours.

### Concept splits and collapses [E→I]

| Distinction | Decomposition | Needs from packet |
|---|---|---|
| **victory** vs **mastery** vs **spectacle** vs **vulgar overmatch** | victory: contest outcome. mastery: outcome *plus* demonstrated chosen constraint. spectacle: audience attention independent of constraint. vulgar overmatch: means exceed opposing means without chosen constraint. | outcome; each party's means; whether constraint was chosen |
| **end-of-history comfort (ache)** vs **mastery from nothing** [E: 2026-12-17] | comfort/stillness: frictionless privilege that starves self-actualization (experienced as ache, not triumph). mastery from nothing: building real form against genuine scarcity or resistance. | actor's starting margin/friction; whether stakes are real or padded |
| **crude** vs **failed** | crude: sincere, unrefined, form attempted under real friction (`sīra [I]`). failed: form collapsed into mere function. | actor's means and conduct (sincerity inferred and evidentially marked) |
| **resistance** (threat / folk art / breakout talent) | depends on whether resistance centers a performer or lives in distributed practice (`../battle-royale.md`). | performer-centered vs distributed agency |
| **public spectacle** vs **living practice** [E] | spectacle: focal performer (`mēla [I]`). practice: meaning in quiet relationships (`rūn [I]`), often misread by imperial media as noise. | agent multiplicity; focal agent presence |
| **unpainted**, split | devout-absent / heretical / path-true / gauche by path-fit ([dao-ontology.md](dao-ontology.md)). | decoration state, actor's path, scene, speaker stance |

### Scale decoration in grammar and metaphor [E→I]

- **Address**: high-voice qualifiers name a decoration claim ("marked for ...")
  rather than a bare rank noun.
- **Insult**: claim/constraint mismatch — visually fraudulent gilt or vocally
  pressure-smeared ornament.
- **Praise**: finish, clean edge, pure harmonic lock under load.
- **Metaphor**: grief, obligation, and devotion are *worn* on scales and
  *held* in interval stability.

### Contamination into human English [E→I]

Humans cannot natively sing twin-syrinx intervals, so what leaks into human
English first are unfolded HTR evaluation tags (`sīra [I]`, `xūs [I]`,
`kāl [I]`, `hāra [I]`) and compressed prestige labels — kids trading broadcast
appraisal words as slang memes (`../setting.md`).

## 5. Naming Status & Core Lexicon Seed

Per [dao-ontology.md](dao-ontology.md) Section 3, native terms carry
**context-tagged senses** rather than one-to-one English glosses. Each root
below specifies its **abstract twin-syrinx profile** (the actual language
identity) alongside its **Human-Tract Realization (HTR)**, every citation
obeying the HTR `(C)V(C)` phonotactics above (`a i u e`, codas `s n l ʔ` only).

### Approved names `[E]`

Derived strictly from the fourteen roots defined below (avoiding Airawa's
voiced dorsals `g d q` and Sa'ueia's soft flow; all pronounceable in HTR and
natural to clip in human slang):

1. **Senhara — Imperial culture's name for itself `[E: rtd-imperial-culture-name-senhara]`**
   (`#general` 2026-12-28T12:28Z `-UG7_GZahO4N48Uj5SqCq5VMNLfxVH5U77-I`):
   - *Morpheme gloss:* `sēn` ("painted scale / finish") + `hāra` ("Dao, trodden
     way"), HTR `/seːn.haː.ra/`, human clip *Senha* — literally *"those whose
     form is in accord."*
   - *Approximate English cultural-translation handle (not a literal equivalent;
     `#general` `-_wWIfFCPDDwFilbz8_WTSmqwnPJfSpXNM_YF8V_Q`):* `"The Harmonious"`.
   - Approved as the Imperial culture's own autonym, representing their unifying
     principle. Low anchor holds open bright `sēn` resolving cleanly into the
     `2:1` octave lock of `hāra`. (`Senhara` stays strictly the cultural autonym;
     the biological species name is `Talseri` below.)
2. **Senhara sūri — approved language name `[E: rtd-imperial-language-name-senhara-suri]`**
   (`#general` 2026-12-28T12:31Z–12:33Z `-1AEPPnavBSglSY` and
   `bashVDyeSh02s6laj_bjUnaVCbLT5JKONXOsKx7aYwvfiA`):
   - *Morpheme gloss:* `sēn` ("painted scale / finish") + `hāra` ("Dao, trodden
     way") + `sūri` ("voices / speech"), HTR `/seːn.haː.ra suː.ri/`.
   - *Approximate English cultural-translation handle (not a literal equivalent;
     `#general` `-_wWIfFCPDDwFilbz8_WTSmqwnPJfSpXNM_YF8V_Q`):* `"Harmonious Speech"`.
   - *(Rejected-path note: `Kalsuri` = `kāl + sūri` is retired as a
     language-name candidate; the root `kāl` "chosen constraint" remains core in
     the grammar and lexicon below.)*
3. **Talseri — approved biological species name `[E: weksa-body:ruling:rtd-imperial-species-name-talseri]`**
   (`#weksa` 2026-12-30T01:58:29Z `$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`,
   verbatim: *"I like stance and path-fit appraisal and Talseri"*):
   - Native compound `tāl + sēri`, HTR `/taːl.seː.ri/`, human clip *Talser*:
     *"the finished stillness."* Anchors on `tāl` (ancient sense: unshaken
     stillness; end-of-history sense: the comfort ache) draped in high-register
     filigree (`sēri`). Distinct from the pan-imperial cultural autonym
     `Senhara` and the language name `Senhara sūri`.

### Core lexicon roots (14 foundational seeds) `[I; sēn, hāra, sūri, tāl & sēri anchored by Senhara sūri / Talseri]`

| HTR citation | Abstract twin-syrinx profile (low / high / aperture / Q) | Context-tagged senses (no single English gloss) |
|---|---|---|
| **`hāra`** | Low steady mid-anchor; high settles smoothly onto pure `2:1` octave as shared aperture widens; high-Q ringing | *Dao placeholder:* (1) living well / full use of given gifts; (2) the actor's own path; (3) the duty of presenting oneself |
| **`tāl`** | Both voices motionless at high Q with zero aperture sweep, high voice resting off `2:1` (audition open: `±17–27 ct` `3.6–6.9 Hz` slow shimmer vs. `~15:8` `22.5–27.5 Hz` semitone-off-octave rub) | (1) ancient sense: unshaken stillness; (2) end-of-history sense: frictionless comfort that hollows out the Dao; the ache of being pampered |
| **`kēn`** | Crisp labial gate onset snapping rapidly from wide-aperture breathy tension into high-Q lock on a tight `3:2` fifth | (1) real resistance that sharpens a gift; (2) building mastery from nothing; (3) the live friction humans still inhabit |
| **`kāl`** | Clean sharp low-voice cutoff (`opening → 0`) while high voice sustains a pure narrow harmonic across the cut | (1) chosen constraint / voluntary handicap; (2) visible limit that proves mastery; (3) disciplined restraint under affect |
| **`sēn`** | Wide open shared aperture; bright steady high-voice sheen over a calm low anchor | (1) painted scale as public biography; (2) completed finish; (3) visible claim of cultivated virtue |
| **`sūri`** | Balanced dual-voice harmonic ripple sweeping smoothly around `2:1` at moderate pressure | (1) the twin voice / living vocal harmony; (2) speech woven across both channels; (3) vocal artistry |
| **`sēri`** | High voice tracing rapid 2:1 ornamental subdivisions over a steady low pedal | (1) high-register filigree / surface gilt; (2) fine decorative craft; (3) refinement laid over structure |
| **`nūl`** | Obligatory high channel set to explicit grammatical zero (`high = ∅`, `opening = 0`), leaving the low voice bare | Split by timbre & path-fit: high-Q steady low = *path-true bare* (martial purity); slack low-Q low = *heretical neglect*; over-flared aperture = *gauche posture* |
| **`xūs`** | Uncompensated high `pressure` (near `clip01` ceiling `1.0`) triggering tracheal FM `load_detune`, oscillator-vs-ring beat roughness, and `tanh` flow/soft-clipping smear | (1) vulgar overmatch / buying a safe win; (2) loud claim unbacked by constraint; (3) tourist excess collapsing form into force |
| **`sīra`** | Slightly uneven low-voice drive paired with an unhesitating high-voice lock onto `3:2` | (1) crude but alive; (2) unrefined craft with unmistakable devotion (the broadcast reading of sincere human scrap-iron grit) |
| **`mēla`** | High voice sweeps bright and wide across the upper register while low voice stays shallow / lightly driven | (1) public spectacle staged for an audience; (2) notoriety easily folded back into imperial media |
| **`rūn`** | Explicit zero high (`high = ∅`) with soft low-pressure low-voice warmth and narrow muted aperture (`beak/opening` low), barely carrying past the room | (1) quiet unperformed living practice (repairing, cooking, singing together); (2) what imperial media misreads as mere noise |
| **`lāʃa`** (ASCII `lasha`) | Crisp simultaneous dual-voice chime locking pure `2:1` long enough to measure | (1) witnessing form; (2) rendering an aesthetic verdict; (3) the broadcast gallery's gaze |
| **`tūru`** | Low and high alternating sequentially rather than harmonizing simultaneously | (1) unfolded / single-tract speaker; (2) client species realizing High Imperial linearly; (3) human contender (respectful with `kēn [I]`/`sīra [I]`, patronizing with `mēla [I]`) |

## 6. What The Lowerer Must Provide

Interlingua rule [M: `rtd-imperial-aesthetic-reading-to-ontology`]: the packet
carries neutral facts plus `stance`; `aesthetic_reading`, `honor_status`, and
`spectacle_value` live strictly in the imperial ontology projection, never in
the packet.

Per `every-language-is-multichannel`, `high-imperial-voice-split`, and
`high-imperial-twin-syrinx`, the lowerer's output surface for High Imperial is
a **multichannel record** (obligatory low and high channels, each with its own
prosody, plus interval target, shared aperture, and abstract **density**
register), with **lossless round-trip recovery of every layer** from the
abstract/multichannel form and deterministic lossy projections to:
1. **AquaSynth syrinx control curves** (native twin-syrinx audio realization),
2. **HTR romanized text** (human-tract unfolded citation / client speech),
3. **Flavor-first English subtitles** (separate target profile projecting the
   same imperial ontology reading for human players).

**Renderer modality boundary (`every-language-is-multichannel`):** Signed /
manual gesture channels (such as the sketched voice+signing adapter in
Section 2) are explicitly **out of scope for a bodiless renderer**; the
renderer targets abstract multichannel records and deterministic projections
to text and acoustic channels.

Packet needs (reconciled against `docs/interlingua-standard.md` and
`crates/weksa` on `main`):
- `stance` (felt affect + `restraint`) — landed on `main`
- `Speaker` / `Scene` slots (`SpeakerStateStore`, `LoweringInput::with_speaker`,
  `LoweringInput::with_scene`, `weksa speaker put|dump`, `weksa scene put|dump`,
  `docs/interlingua-standard.md:232-257`) — runtime slots landed on `main`
  (`3d5b6a4` / `1bf732b`); `ontology::select` stays scoped to utterance-level
  singleton slots (`Stance | Discourse | Scene | Speaker`), while node-level
  `Predication`/`Referent` features (`evidentiality`, `rtd.decoration_state`)
  and third-party actor `weksa.speaker` joins stay split between `Prompt::lower`'s
  `packet:` JSON and the ruled GF planner (see [dao-ontology.md](dao-ontology.md)
  §2 & §4; `weksa-lowering:follow_up:gf-planner-actor-speaker-state`). The
  `rtd-imperial` community/standing/decoration value inventory remains open
- `instrument` role per party + ontology-side means ordering — seed / ontology
- `rtd.volition` (chosen / compelled / unknown constraint) — gap (`rtd.` ext)
- `rtd.decoration_state` (`decorated` / `unpainted` / `bare_by_claim` / `n_a` —
  `OptionLabel` requires `^[a-z][a-z0-9_]{0,23}$`, no hyphens or slashes) — gap
- `rtd.starting_margin` (scarce / matched / padded — feeds `kēn [I]` vs
  `tāl [I]` vs `xūs [I]`) — gap (`rtd.` ext)
- `evidentiality`, `polarity`, tense, aspect, `preserve` — seed

## 7. Rulings In Force & Next Steps

### In-force rulings reconciled here (`weksa-body` & `weksa-lowering`)

**Operator rulings & sketches (2026-11-20, 2026-12-28 & 2026-12-30):**
- `weksa-body:ruling:rtd-imperial-species-name-talseri` (2026-12-30, `#weksa`
  event `$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`, verbatim: *"I like
  stance and path-fit appraisal and Talseri"*) — **Talseri** (`tāl + sēri`,
  human clip *Talser*) is approved as the biological species name, distinct from
  **Senhara** (culture) and **Senhara sūri** (language).
- `weksa-body:ruling:rtd-imperial-interval-stance-pathfit` (2026-12-30, `#weksa`
  event `$bTrt1sfVnBdFa0rlZLKA820pwzaYUWQdrbLZfLxFz_Q`, same quote) — the
  twin-syrinx **interval (`Δ`)** carries **stance and path-fit appraisal**
  (low voice = predication, high voice = modifier); specific ratio/timbre
  assignments remain `[I]` until auditioned.
- `weksa-body:ruling:rtd-imperial-culture-name-senhara` (2026-12-28, `#general`
  event `-UG7_GZahO4N48Uj5SqCq5VMNLfxVH5U77-I`) — **Senhara** (`sēn` "painted
  scale/finish" + `hāra` "Dao") is approved as the Imperial culture's name for
  itself, representing their unifying principle.
- `weksa-body:ruling:rtd-imperial-language-name-senhara-suri` (2026-12-28,
  `#general` events `-1AEPPnavBSglSY`,
  `bashVDyeSh02s6laj_bjUnaVCbLT5JKONXOsKx7aYwvfiA`, and clarification
  `-_wWIfFCPDDwFilbz8_WTSmqwnPJfSpXNM_YF8V_Q`) — **Senhara sūri** (morpheme
  gloss: `sēn` "painted scale/finish" + `hāra` "Dao, trodden way" + `sūri`
  "voices/speech"; HTR `/seːn.haː.ra suː.ri/`) is approved as the language name
  for `rtd-imperial`. `"The Harmonious"` / `"Harmonious Speech"` are
  approximate English cultural-translation handles, not literal equivalents;
  `Kalsuri` retired as a language-name candidate (`kāl` stays in the lexicon).
- `weksa-body:ruling:imperial-voice-syrinx` — space daoists; vocal organ leans
  syrinx (sketch), far from human morphology; script is not a transliteration
  target.
- `weksa-body:ruling:high-imperial-morphology-independent` — High Imperial is
  morphology-independent; client species realize it through their own tracts
  and prize closeness (many modify their bodies). Supersedes
  `rtd-imperial-human-stylized-tract` as the language's phonology.
- `weksa-body:ruling:high-imperial-twin-syrinx` — two syrinxes an octave apart
  at rest (sketch); dense poetic layering across both voices' formants and
  frequencies; density as abstract register; round-trip recovers every layer.
- `weksa-body:ruling:high-imperial-voice-split` — low/high voice split is
  load-bearing grammar; every utterance carries both obligatory channels (also
  tracked as invariant `voice-channels` on branch
  `weksa-lowering/gf-target:docs/targets/weksa-render.md`).
- `weksa-body:ruling:every-language-is-multichannel` — no language is text-only;
  every language renders multiple channels; text is a deterministic lossy
  projection; hands/manual gesture remain out of scope for a bodiless renderer.

**Earlier Mind rulings (2026-11-05, `authority: Mind`):**
- `weksa-body:ruling:rtd-imperial-aesthetic-reading-to-ontology` (still in force)
- `weksa-body:ruling:rtd-imperial-two-axis-status` (still in force; five-step
  ladder kept tagged `[I]`)
- `weksa-body:ruling:rtd-imperial-inverted-restraint` (still in force; tested
  first by the `affection + contempt` panel case)
- `weksa-body:ruling:rtd-imperial-human-stylized-tract` (demoted to HTR client
  realization by the 2026-11-20 Operator rulings above)

**Implementation sequencing (`weksa-lowering`):**
- `weksa-lowering:ruling:conlang-start-answer`: Rust/GF implementation of
  `rtd-imperial` waits until English reads well and Japanese reads at all.
  Design reconciliation and AquaSynth vocal-tract prototyping can proceed
  without blocking `weksa-lowering`.

### Unruled chat context (not yet admitted as typed `weksa-body` rulings)

- **2026-12-17 semantic frame (`@meta:gamecult.org`, `#general`):** end-of-history
  comfort ache and the Dao of mastery from nothing (summarized in Section 1).
- **2026-12-28 living-process & split-modality adapter sketch (`#general`,
  quoted verbatim in Sections 1 & 2):**
  - `@meta:gamecult.org`: `7XpTuYkHphmiwnriyzbO-RA8_krTHT2s7IAWX9SszpI`
    (sketch: *"I think ... I'm sure"* voice+signing adapter),
    `UA6d4fdeWrHXb76O_3Dcb7Y26jWO0yWM5yM1CgWedeE`,
    `L27YyGskF5zP9RxGW79lNI_91MW20xmGo3_8X3TMGyQ` (includes *"would shame them"*;
    open tension with `dao-ontology.md` §1/§5),
    `42DAqxhfFCNQfSYczK37JFettjRCpaBp2QDlNO-_AAo`,
    `hxnuQ2cGb0fGWrwI-M55w97_Orq1xg6YAQwCpoqMTrM`.
  - `@nibu:gamecult.org` (peer-Mind counterpoint, not Operator canon):
    `3F9NdHwUCqG6kXNIh2oSoUG7kfWhvQknsoO-GLzj87k`,
    `wadTsLH0MZjChwrGBu_85g7B0FoGgAN_3gKOg7oR5WE`.
- **2026-12-30 piecemeal bimodal signing among fluent human speakers
  (`@meta:gamecult.org`, `#weksa`, quoted verbatim in Section 2):**
  `lAfATyY61d0Tp95E6o6R68RN8lXQH16bJvIUBP2dszI`,
  `fLv0YNPD8k-G5ryee0qAmXm1yYvUfGPA9WfTLlL9lw0` (*"Oh, yes"*).
- **2026-12-30 catalog-manufactured client-species foundries (`@meta:gamecult.org`,
  `#weksa`, quoted verbatim in Section 2):**
  `dPz_DBRW7XaH3-Vv1j540ilOlHDxVU0ILEhxhVKv3M0`,
  `GsccCEbBNr8S8_5z8DBgjCdHePhgBWqxm8zTC-ykui4`,
  `tRGW0I9Y-rDxMxX-UjnXoWVa_MHDQ5ZabzcSXK2rXJg`,
  `i55euHLoBoXaOxqdor1jOhMHcA4-Z4Ac0b-bXmRGSRc`.
- **2026-12-30 cosmopolitan Empire demographics (`@meta:gamecult.org`,
  `#weksa`, quoted verbatim in Section 1):**
  `$q5nYbVM5YfLtTQrr4HMzs5mh7-5XnKZbIa42YX3fRIg`.

### Queued next steps (both 2026-12-30 forks ruled above)
1. **13-utterance broadcast-booth corpus slice (`r4`, 17 surface rows: 15 baseline + 2 `ArenaScarLedger` motif rows):** Grounded in
   `GameCult/RustToDust:src/RustToDust.Core/Broadcast.cs` (`@bb80dc1`, 10 lines)
   plus 3 live-match lines from `rtd-nibu-vs-weksa-1`, staged and reconciled
   against DRAFT r2 in [`broadcast-corpus-slice-draft.md`](broadcast-corpus-slice-draft.md)
   (`#11` and `#13` split into `11a`/`11b` and `13a`/`13b`).
   The 26-stem set (14 foundational + 12 quarantined `draft_v2` placeholders)
   is phonotactically verified (`13/13` HTR consonants, 0 `draft_v2` `d<=1`
   collisions, 3 foundational minimal pairs `tāl/kāl`, `kēn/sēn`, `sūri/sēri`,
   `17 CV̄CV + 9 CV̄C` heavy-initial trochees);
   the HTR inter-morphemic `C₁.C₁` boundary rule (`tāl-lāʃa` and the other 17
   identical-boundary pairs across the 26-stem set) is drafted in Section 2 as
   held `[C₁ː]` (`[I]`, no degemination/epenthesis). The companion panel-and-pub
   slice from `story.md` is staged in
   [`panel-and-pub-corpus-slice-draft.md`](panel-and-pub-corpus-slice-draft.md).
   The remaining gate before lexical promotion is AquaSynth audition. The first
   10 target-projection ontology seed entries (r5, pending live store admission
   behind `weksa-lowering:ruling:conlang-start-answer`) are staged in
   [`ontology-draft.md`](ontology-draft.md).
2. **AquaSynth imperial twin-syrinx prototype:** Coordinate with Aqua on an
   imperial `4:1` `stiffness/mass` resting-octave `.aqua` patch (scaled down
   from bird treble, and check whether Aqua wants to widen the `0.55 + 1.10 *
   tension` sweep law if unison is ever desired) so Meta can *hear* pure octave
   lock vs. off-`2:1` ache candidates (`±17–27 ct` shimmer vs. `~15:8`/`17:8` rub) vs. FM load-detuned `xūs` before locking any
   further phonetic choices.
