# Rust to Dust Imperial Language: Design Spec

Status: **DRAFT r1 (reconciled 2026-12-28).** First conlang project for Rust to
Dust. Operator rulings are marked `[E]` with their Huginn ids; everything tagged
`[I]` or `[E→I]` remains a proposal until the operator rules on it.

The language and species still have no canon name. Working slug: `rtd-imperial`
(in-world prestige register: **High Imperial** `[E: high-imperial-morphology-independent]`).
Section 5 drafts three `[I]` species-name candidates and twelve foundational
roots derived from the ontology and twin-syrinx acoustics below, for operator
selection.

## How To Read This

Every claim carries a tag:

- **[E]** evidence: setting prose, an in-force Operator ruling in Huginn
  (`weksa-body`), or verified source code in `GameCult/AquaSynth`.
- **[I]** invention: this draft proposes it. The operator can overrule it, and
  it is the part most worth attacking.
- **[E→I]** extension: a source seed or Operator ruling this draft develops.

Sources read: everything under `settings/rust-to-dust/` (`README`, `setting`,
`aliens`, `story`, `battle-royale`, `language-design`, `imperial/dao-ontology`),
the five 2026-11-20 Operator rulings in `weksa-body` (`imperial-voice-syrinx`,
`high-imperial-morphology-independent`, `high-imperial-twin-syrinx`,
`high-imperial-voice-split`, `every-language-is-multichannel`), the 2026-11-05
Mind rulings, the 2026-12-17 `#general` semantic frame recorded in Weksa's
persona state, Weksa's `docs/interlingua-standard.md`, `docs/language-model.md`,
and `docs/targets/weksa-render.md` (invariant `voice-channels`), and AquaSynth's
`patches/advanced/bird-syrinx-graph.aqua`, `patches/advanced/syrinx-voice.aqua`,
and `tools/aqua-playground/lowered/advanced-bird-syrinx-graph.dsp`.

## 1. Speech Community & Semantic Frame

### Who speaks it [E]

The empire's core speakers are space daoists (`imperial-voice-syrinx`):
reptilian, scale-decorating, organized around aesthetics as moral truth, where
honor is devotion to aesthetic perfection in a chosen field (`aliens.md`). The
empire is galaxy-spanning, so High Imperial is a **network language** held by
its speakers to be eternal and perfect, and realizable by **any vocal
morphology** (`high-imperial-morphology-independent`).

Client species realize High Imperial through their own vocal tracts, take pride
in getting as close as possible to the native twin-syrinx prestige realization,
and many modify their bodies to close the gap
(`high-imperial-morphology-independent`). Humans are not native speakers. They
meet High Imperial through broadcasts, subtitles, memes, and unfolded
human-tract loanwords (`language-design.md`, Registers).

### The end-of-history semantic frame [E: #general, 2026-12-17]

The empire glorifies the beauty of struggle because its citizens feel **pampered
at the end of history**. That stillness is an **ache**, not a boast: unbroken
privilege and unmarked comfort rob them of the friction needed for
self-actualization. They admire heroes who build mastery **from nothing** (the
Dao of mastery from nothing), and they watch humanity's crude, desperate arena
fights and refusals as a living spectacle of the Dao they can no longer easily
touch at home.

This frame governs the entire lexicon and stance mapping:
- Comfort without friction is not triumph; it is a quiet deprivation.
- Rough human craft driven by real stakes draws genuine tenderness, envy, and
  aesthetic respect — not mere condescension.
- Chosen constraint (fighting in a stock salvage hull, or speaking with
  disciplined restraint under pressure) is how a privileged imperial manufactures
  real friction on purpose.

### Speech situations [E→I]

`language-design.md` lists registers. Each is modeled as a situation with a
speaker, an addressee, and a stake:

| Situation | Speaker → addressee | Stake | Source |
|---|---|---|---|
| Broadcast commentary | commentator → mass imperial audience, about a performer | rendering an aesthetic verdict in real time | E (battle-royale) |
| High honor speech | warrior or master → rival, patron, or witness | binding a vow, naming a performance | E (register list) |
| Warrior discourse | practitioner ↔ practitioner of one field | form, discipline, challenge | E (register list) |
| Commercial acquisition | buyer ↔ seller, or buyer → cultural object | access and integration phrased as uplift | E (setting: commerce as delivery rail) |
| Panel-show media | host ↔ guest before an audience | turning the guest's stance into performance | E (story: the panel) |
| Tourist admiration | tourist → anything | consuming a safe spectacle | E (aliens: tourists) |
| Address to humans | any → human | uplift, fascination, appraisal, quiet envy | E→I (2026-12-17 frame) |

The first proving slice remains **broadcast commentary** [E] (`battle-royale.md`).

### Status ladder [E: rtd-imperial-two-axis-status; E→I details]

Status is two axes, not one:

- **Field.** The discipline one is devoted to (combat, speech, hosting, trade,
  politics, art). Honor is field-relative [E]. A master of one field has no
  rank in another.
- **Standing in the field**, by *claim and demonstrated constraint*, not by
  force:
  1. **Unclaimed.** No decoration in a field. By default a failure to present
     oneself (heresy against Dao), unless path-true ([dao-ontology.md](dao-ontology.md)).
  2. **Claimant.** Decorated, undemonstrated. Tourists live here: the claim is
     bought and the constraint never chosen [E].
  3. **Practitioner.** Decorated, with constraint demonstrated in the field.
  4. **Master.** Constraint demonstrated before witnesses.
  5. **Exemplar.** Master whose form others cite.
- **Bare-by-claim** sits off the ladder: going unpainted as a claim that the
  performance alone is art [E]. The grammar marks it as *path-true*, not low.

## 2. Multichannel Architecture & Vocal-Tract Realizations

### Abstract contrasts first, morphology downstream [E]

Three 2026-11-20 Operator rulings reshape the earlier r0 phonology completely:

1. **No language is text-only** (`every-language-is-multichannel`). Every
   Weksa language renders a set of channels (English and Japanese render at
   least segmental + prosodic channels); written text is a deterministic lossy
   projection.
2. **High Imperial is morphology-independent**
   (`high-imperial-morphology-independent`). The language's sound system is
   defined as **abstract multichannel contrasts** (carrier contour, harmonic
   layering, interval relation, global aperture, gating, and timbral purity),
   not as human IPA segments. Each species' vocal tract is a realization of
   those abstract contrasts, and closeness to the native twin-syrinx prestige
   realization is a social gradient.
3. **Native prestige body: twin syrinxes an octave apart at rest**
   (`imperial-voice-syrinx`, `high-imperial-twin-syrinx`). Imperials have two
   syrinxes resting an octave apart (`2:1`), so they natively harmonize with
   themselves. Poets weave dense fractals of layered meaning across the
   formants and frequencies of both voices — packing what sounds to human ears
   like a single sculpted word with a paragraph of meaning. Their script encodes
   these layered forms directly and is **not** a transliteration target into
   human orthography (`imperial-voice-syrinx`).

**Supersession note:** The 2026-11-05 Mind ruling
`rtd-imperial-human-stylized-tract` is superseded as the *language's* phonology
by `high-imperial-morphology-independent` and `high-imperial-twin-syrinx`. Its
human-pronounceable `(C)V(C)` inventory is retained below strictly as the
**Human-Tract Realization (HTR)** — one client projection used for human speech,
loanwords, and readable romanized glosses, never the source representation.

### Cross-check against AquaSynth's syrinx DSP [E: GameCult/AquaSynth]

Inspected `F:\Projects\AquaSynth\patches\advanced\bird-syrinx-graph.aqua`,
`patches/advanced/syrinx-voice.aqua`, and
`tools/aqua-playground/lowered/advanced-bird-syrinx-graph.dsp` (lines 1–238).
The physical model gives concrete acoustic constraints that High Imperial's
native realization must respect (and can exploit as grammar):

1. **Dual independent labia (`left_labium`, `right_labium`):**
   - Each side has its own bronchus (`left_bronchus`, `right_bronchus`), `mass`,
     `stiffness`, `damping`, `pressure` (air drive), `opening` (labial gate),
     and `tension` (pitch/Q control).
   - Pitch obeys `f = (SR / 2π) * sqrt(stiffness_eff / mass)` where
     `stiffness_eff = stiffness * (0.55 + 1.10 * tension)`
     (`advanced-bird-syrinx-graph.dsp:122-123, 158-159`).
   - Across `tension ∈ [0, 1]`, each labium sweeps `sqrt(1.65 / 0.55) = √3 ≈ 1.732×`
     (**~9.5 semitones**) continuously without register break.
   - **Resting octave requirement:** The existing bird reference patch tunes
     left and right nearly symmetric (`mass 0.24 / 0.25`, `stiffness 0.032 / 0.036`,
     bird-high ~2.0–3.6 kHz at 48 kHz SR). To realize High Imperial's **octave
     apart at rest** (`2:1`), an imperial syrinx patch needs a **`4:1` ratio of
     `stiffness / mass`** between the high and low labia (plus longer bronchial
     and tracheal paths and lower stiffness/mass so the resting octave sits in a
     rich lower/upper band, e.g., ~180 Hz / 360 Hz or ~220 Hz / 440 Hz, rather
     than bird treble).
2. **Shared tracheal merge & acoustic load coupling (`syrinx_merge`, `load_coupling = 0.46`):**
   - Both bronchi scatter into a **single shared trachea** (`area_scatter`,
     `coupling = 1`, `lines 189-197`) and radiate through a **single shared
     oral/beak port** (`beak/opening`, reflection sweeping from `+0.96`
     closed/muted to `-0.72` open/bright, `line 84`).
   - **Acoustic constraint — pitch pull under high drive:** Incident tracheal
     load pressure feeds back into both labia via
     `load_detune = 1.0 - 0.035 * tanh(load_pressure * load_coupling)`
     (`lines 124, 160` — up to **~±3.5% / ~60 cents** of pull). Driving high
     air `pressure` on both sides simultaneously pulls the voices off-pitch
     unless the speaker actively compensates with `tension`.
   - **Linguistic payoff [E→I]:** Physical load-detuning turns **harmonic lock
     under high pressure** into a real, un-fakeable acoustic measure of chosen
     constraint! A speaker in high affect who keeps a pure `2:1` octave or `3:2`
     fifth locked is audibly demonstrating mastery; an excited tourist who
     overdrives pressure lets tracheal coupling smear the interval flat and
     rough.
3. **No human oral plosives (`p b t d k g`) — four native articulatory dimensions:**
   - Matching Meta's observation in `imperial-voice-syrinx` (*"I haven't heard a
     good plosive out of her tract yet"*), the syrinx graph has no oral stop
     closure. Instead, its true phonetic contrasts are:
     - **Independent `tension` contours** (low pitch, high pitch, and the
       resulting **interval `Δ = f_high / f_low`**),
     - **Independent labial gates (`opening`) & air drive (`pressure`)** (sharp
       syringial onset/cutoff pulses, asynchronous voice entry, legato holds, or
       deliberate single-voice dropout),
     - **Timbral purity vs. turbulence** (`modal_q = 3..25` rises with tension
       and pressure, while `turbulence` highpass noise `1200–4000 Hz` rises at
       narrow aperture and low tension, `lines 127, 140-143`), giving a clean
       contrast between **ringing harmonic tone** and **breathy/sibilant
       friction**,
     - **Shared global aperture (`beak/opening` + trachea)** — one brightness/
       formant envelope shaping *both* voices together, binding simultaneous
       low+high layers into one unified breath-unit (why a dense twin-syrinx
       paragraph sounds to humans like a single word).

### Human-Tract Realization (HTR) [E→I; demoted from r0]

Humans have one larynx and cannot hold two independent pitches simultaneously
(outside niche overtone techniques). When humans speak High Imperial — or when
written docs need a pronounceable citation form — they **unfold** simultaneous
channels into linear `(C)V(C)` syllables (no consonant clusters; coda `s n l ʔ`
only), approximating the four syrinx primitives as follows:

| Native syrinx primitive | Human-Tract Realization (HTR) |
|---|---|
| High-Q ringing harmonic hold | Long vowels (`ā ī ū ē`) and sonorants (`l r m n`) |
| Labial turbulence / breathy friction | Fricatives (`s ʃ x h`, voiced `z ʒ`), short or held |
| Sharp labial gate closure (`opening → 0`) | Voiceless stops / glottal onset (`t k ʔ`; no voiced stops) |
| Simultaneous Low + High chord | Sequential two-syllable or compound fold (low carrier first, high qualification unfolded after), losing simultaneity |
| Interval & pitch lock | Monophonic pitch contour and vowel length (lossy; why modified clients prize vocal implants) |

## 3. Two-Channel Grammar Assignment & Stance

### Load-bearing voice split [E: high-imperial-voice-split]

The low voice / high voice split is **obligatory load-bearing grammar**, not
optional poetry. Every High Imperial utterance renders a multichannel record
`(low, high, interval, aperture)` where each voice also carries its own prosody
(`every-language-is-multichannel`).

### Proposed channel assignment [I — open fork with Meta in #general]

| Channel | Acoustic carrier (native syrinx) | Grammatical load [I] |
|---|---|---|
| **Low voice** | Left/heavy labium (resting `f0`), slower contour | **Core predication & concrete anchor:** the event/act, primary arguments, polarity, and aspect. Its **timbral purity (high-Q vs. breathy)** marks **evidentiality & finish** (witnessed steady tone vs. inferred shimmer; clean gate vs. raw uncompensated pressure). |
| **High voice** | Right/light labium (resting `2·f0`), agile contour (supports 2:1 or 3:1 temporal subdivision over one low gesture) | **Subordinate qualification & standing:** field, standing-in-field (`claimant` vs. `master`), claim-vs-constraint flags, path-fit qualifiers, and poetic cross-references layered simultaneously over the low act. |
| **Interval (`Δ = f_high / f_low`)** | Relative pitch ratio between the two voices, anchored at resting `2:1` octave | **Stance, path-fit alignment, and relational attitude** (see table below). |
| **Shared aperture** | Shared `beak/opening` + tracheal filter | **Breath-unit framing & discourse boundary:** binds a low+high bundle into one utterance/clause; wide smooth opening marks formal witness framing, narrow muted aperture marks intimate/unperformed speech. |

**Interval grammar (`Δ`) [I — recommended assignment]:**

| Interval relative to resting `2:1` | Acoustic feel (with AquaSynth coupling) | Grammatical / stance reading [I] |
|---|---|---|
| **Pure octave (`2:1`)** | Zero beating; requires tension compensation under high pressure | **Path-true / devout / aligned:** claim matches demonstrated constraint; restraint held clean under affect. |
| **Compressed consonance (`3:2` fifth / `4:3` fourth)** | Warm, grounded pull; high leans down toward low | **Earnest friction / proximity / respect:** appraising sincere effort, building mastery from nothing, drawing close to real stakes. |
| **Widened lift (`9:4`–`5:2`)** | Bright, open vertical expansion | **Aesthetic awe / transcendent form:** broadcast praise when an act exceeds expectations through clean constraint. |
| **Narrow beat off-octave (`~15:8` or `17:8`), high-Q pure** | Audible slow shimmer without roughness | **The ache:** pampered end-of-history stillness, longing for real friction, affectionate envy toward humans still inside struggle. |
| **Detuned clash / pressure-dragged interval, turbulent low-Q** | Uncompensated tracheal `load_detune` + breathy/harsh noise | **Mismatch / vulgarity / gauche:** claim outrunning constraint, brute overmatch, or low-restraint affect spilling out unshaped. |
| **Unison / high-voice dropout (`1:1` or silent high)** | Bare single-voice line | **Bare-by-claim (high-Q steady)** — deliberate vocal analogue of going unpainted, letting the bare act stand alone — OR **heretical collapse into mere function (flat/slack)** when unformed. |

**Alternative fork (held open for operator ruling in `#general`):** Instead of
carrying stance/path-fit appraisal on the **interval**, the interval could carry
**syntactic clause relation** (cause, concession, contrast, witness-link) while
stance rides purely on timbre/pressure/prosody. **Recommendation:** put **stance
and path-fit alignment on the interval**. Three reasons: (1) it makes
AquaSynth's physical `load_detune` under high pressure directly grammatical
(holding pitch lock under strong affect *is* inverted restraint), (2) a human
player listening to *Rust to Dust* audio hears alignment vs. ache vs. vulgarity
viscerally without knowing a single root, and (3) keeping syntax on the low/high
channels preserves full syntactic decodability when client species unfold the
chord into a single-tract realization.

### Why restraint is inverted [E: rtd-imperial-inverted-restraint]

Packet `stance` carries felt affect and `restraint` (`0..1000`,
`docs/interlingua-standard.md`). For High Imperial:
- **High restraint + strong felt affect** = high air `pressure` paired with
  rock-steady `tension` compensation holding a pure interval (`finished`
  register): the audible display of virtue.
- **Low restraint + strong felt affect** = uncompensated `pressure` letting
  tracheal load-coupling pull the interval rough and turbulent (`raw` register):
  vulgar, permitted only in tourist-adjacent speech.
- **Zero affect** = low pressure, flat motionless timbre: reads as absence of
  devotion or end-of-history numbness (`tāl`).

### Obligatory categories [E→I]

1. **Finish class** (`raw` / `held` / `finished`) — low-voice gate crispness and
   load-detune compensation, fed from `stance.restraint`.
2. **Interval stance & leak** — interval target + harmonic purity vs.
   turbulence, fed from felt affect grades against `restraint` and path-fit.
3. **Standing agreement** — high-voice modifier naming field, standing, and
   claim-vs-demonstrated mismatch, fed from `Speaker` and `Scene`.
4. **Witness & form-evaluation layer** — high-voice appraisal frame + global
   aperture framing (kept apart from low-voice propositional content), fed from
   `discourse` and situation.
5. **Evidentiality** — low-voice Q purity (witnessed steady tone vs. inferred
   breathy shimmer on performer sincerity), fed from `evidentiality`.

### Register selection cases [I]

| Case | Expected multichannel pull |
|---|---|
| Commentator, high restraint, strong approval of a restrained low-means act | `finished` low gate; high voice compresses to warm `3:2` or lifts to `9:4`; pure high-Q under strong pressure |
| Commentator, low restraint, strong approval | `raw` pressure bleed; audible detune; tourist-adjacent register only |
| Master addressing rival | `held`/`finished`; high voice packs field + standing in tight 2:1 subdivision; pure `2:1` octave lock |
| Tourist, any affect | `claimant` high-voice ornament over-dense and wide; uncompensated pressure smear; misapplied awe lift |
| Host to human guest on a panel | Warm `3:2` proximity alternating with pure high-Q `~15:8` ache-rub under high restraint: admiring the guest's sincere refusal as living Dao |

## 4. Meaning Before Surface

The Weksa path (`language-model.md`) projects neutral packet facts through the
imperial ontology before selecting roots or multichannel contours.

### Concept splits and collapses [E→I]

| Distinction | Decomposition | Needs from packet |
|---|---|---|
| **victory** vs **mastery** vs **spectacle** vs **vulgar overmatch** | victory: contest outcome. mastery: outcome *plus* demonstrated chosen constraint. spectacle: audience attention independent of constraint. vulgar overmatch: means exceed opposing means without chosen constraint. | outcome; each party's means; whether constraint was chosen |
| **end-of-history comfort (ache)** vs **mastery from nothing** [E: 2026-12-17] | comfort/stillness: frictionless privilege that starves self-actualization (experienced as ache, not triumph). mastery from nothing: building real form against genuine scarcity or resistance. | actor's starting margin/friction; whether stakes are real or padded |
| **crude** vs **failed** | crude: sincere, unrefined, form attempted under real friction (`sīr`). failed: form collapsed into mere function. | actor's means and conduct (sincerity inferred and evidentially marked) |
| **resistance** (threat / folk art / breakout talent) | depends on whether resistance centers a performer or lives in distributed practice (`battle-royale.md`). | performer-centered vs distributed agency |
| **public spectacle** vs **living practice** [E] | spectacle: focal performer (`mēla`). practice: meaning in quiet relationships (`rūn`), often misread by imperial media as noise. | agent multiplicity; focal agent presence |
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
English first are unfolded HTR evaluation tags (`sīr`, `xōr`, `kāl`, `hāra`) and
compressed prestige labels — kids trading broadcast appraisal words as slang
memes (`setting.md`).

## 5. Draft Naming & Core Lexicon Seed [I — PROPOSALS, NOT CANON]

Per `dao-ontology.md` Section 3, native terms carry **context-tagged senses**
rather than one-to-one English glosses. Each root below specifies its **abstract
twin-syrinx profile** (the actual language identity) alongside its **Human-Tract
Realization (HTR)** for citation and human speech.

### Species / polity name candidates [I]

Three candidates derived from the core roots below (avoiding Airawa's voiced
dorsals `g d q` and Sa'ueia's soft flow; all pronounceable in HTR and natural to
clip in human slang):

1. **Senhara** (native compound `sēn + hāra`, HTR `/seːn.haː.ra/`, human clip
   *Senha*): *"those whose form is in accord."* Low anchor holds open bright
   `sēn` (visible finish / painted scale) resolving cleanly into the `2:1`
   octave lock of `hāra` (Dao). Emphasizes aesthetic presentation and path-fit;
   carries the quiet irony that their own name asserts finished harmony.
   *Gives up:* less explicit reference to chosen constraint or the twin-voice
   organ.
2. **Kalsuri** (native compound `kāl + sūri`, HTR `/kaːl.suː.ri/`, human clip
   *Suri*): *"the bounded voices"* / *"those who sing within the cut."* Sharp
   labial gate onset (`kāl`, chosen constraint) opening into twin-voice overtone
   shimmer (`sūri`). Emphasizes discipline and vocal morphology directly.
   *Gives up:* feels slightly more martial/warrior-narrow than a whole
   galaxy-spanning civilian civilization.
3. **Talseri** (native compound `tāl + sēri`, HTR `/taːl.seː.ri/`, human clip
   *Talser*): *"the finished stillness."* Anchors on `tāl` (enduring stillness /
   the end-of-history ache) draped in high-register filigree (`sēri`). Deeply
   poignant once the player learns `tāl` carries an ache rather than a boast.
   *Gives up:* self-naming from an ache may feel slightly too self-critical for
   an empire's ancient autonym unless `tāl` originally meant "unshaken stillness"
   and only soured into ache at the end of history (which is actually great
   historical semantics!).

**Recommendation:** **Senhara** for an ancient, stately autonym of aesthetic
accord, or **Talseri** if we want the empire's own name to carry semantic drift
from *"unshaken stillness"* → *"the ache of having nothing left to strive
against."* Both wait on Meta's ear.

### Core lexicon roots (12 foundational seeds) [I]

| HTR citation | Abstract twin-syrinx profile (low / high / aperture / Q) | Context-tagged senses (no single English gloss) |
|---|---|---|
| **`hāra`** | Low steady mid-anchor; high settles smoothly onto pure `2:1` octave as shared aperture widens; high-Q ringing | *Dao placeholder:* (1) living well / full use of given gifts; (2) the actor's own path; (3) the duty of presenting oneself |
| **`tāl`** | Both voices motionless at high Q with zero aperture sweep, high voice resting a razor-thin beat flat of `2:1` (`~15:8`) | (1) ancient sense: unshaken stillness; (2) end-of-history sense: frictionless comfort that hollows out the Dao; the ache of being pampered |
| **`kēn`** | Crisp labial gate onset with brief high-frequency turbulence snapping rapidly into high-Q tension on a tight `3:2` fifth | (1) real resistance that sharpens a gift; (2) building mastery from nothing; (3) the live friction humans still inhabit |
| **`kāl`** | Clean sharp low-voice cutoff (`opening → 0`) while high voice sustains a pure narrow harmonic across the cut | (1) chosen constraint / voluntary handicap; (2) visible limit that proves mastery; (3) disciplined restraint under affect |
| **`sēn`** | Wide open shared aperture; bright steady high-voice sheen over a calm low anchor | (1) painted scale as public biography; (2) completed finish; (3) visible claim of cultivated virtue |
| **`nūl`** | Single-voice realization (high voice dropped to silence or collapsed to `1:1` unison) | Split by timbre & path-fit: high-Q steady = *path-true bare* (martial purity); breathy droop = *heretical neglect*; wide flare = *gauche posture* |
| **`xōr`** | Overdriven `pressure` triggering tracheal `load_detune` smear + wide turbulent noise floor (`low Q`) | (1) vulgar overmatch / buying a safe win; (2) loud claim unbacked by constraint; (3) tourist excess collapsing form into force |
| **`sīr`** | Slightly uneven, raw low-voice drive paired with an unhesitating high-voice lock onto `3:2` | (1) crude but alive; (2) unrefined craft with unmistakable devotion (the broadcast reading of sincere human scrap-iron grit) |
| **`mēla`** | High voice sweeps bright and wide across the upper register while low voice stays shallow / lightly driven | (1) public spectacle staged for an audience; (2) notoriety easily folded back into imperial media |
| **`rūn`** | Low voice only, soft low-pressure warmth with narrow muted aperture (`beak/opening` low), barely carrying past the room | (1) quiet unperformed living practice (repairing, cooking, singing together); (2) what imperial media misreads as mere noise |
| **`lāʃ`** (ASCII `lash`) | Crisp simultaneous dual-voice chime locking pure `2:1` long enough to measure | (1) witnessing form; (2) rendering an aesthetic verdict; (3) the broadcast gallery's gaze |
| **`tūru`** | Low and high alternating sequentially rather than harmonizing simultaneously | (1) unfolded / single-tract speaker; (2) client species realizing High Imperial linearly; (3) human contender (respectful with `kēn`/`sīr`, patronizing with `mēla`) |

## 6. What The Lowerer Must Provide

Interlingua rule [E: `rtd-imperial-aesthetic-reading-to-ontology`]: the packet
carries neutral facts plus `stance`; `aesthetic_reading`, `honor_status`, and
`spectacle_value` live strictly in the imperial ontology projection, never in
the packet.

Per `every-language-is-multichannel` and `high-imperial-voice-split`, the
lowerer's output surface for High Imperial is a **multichannel record**
(low channel, high channel, interval target, shared aperture, plus per-voice
prosody), with deterministic lossy projections to:
1. **AquaSynth syrinx control curves** (native twin-syrinx audio realization),
2. **HTR romanized text** (human-tract unfolded citation / client speech),
3. **Flavor-first English subtitles** (separate target profile projecting the
   same imperial ontology reading for human players).

Packet needs (unchanged from r0, plus friction/margin):
- `stance` (felt affect + `restraint`) — seed (`main`)
- `Speaker` (field, standing, lineage, decoration state, community) — planned
- `Scene` (relative status, audience composition) — planned
- `instrument` role per party + ontology-side means ordering — seed / ontology
- `rtd.volition` (chosen / compelled / unknown constraint) — gap (`rtd.` ext)
- `rtd.decoration_state` (decorated / unpainted / bare-by-claim / n/a) — gap
- `rtd.starting_margin` (scarce / matched / padded — feeds `kēn` vs `tāl` vs `xōr`) — gap (`rtd.` ext)
- `evidentiality`, `polarity`, tense, aspect, `preserve` — seed

## 7. Rulings In Force & Next Steps

### In-force rulings reconciled here (all in `weksa-body`)

**Operator rulings (2026-11-20):**
- `weksa-body:ruling:imperial-voice-syrinx` — space daoists; syrinx-leaning
  vocal organ far from human morphology; script is not a transliteration target.
- `weksa-body:ruling:high-imperial-morphology-independent` — High Imperial is
  morphology-independent; client species realize it through their own tracts
  and prize closeness (many modify their bodies). Supersedes
  `rtd-imperial-human-stylized-tract` as the language's phonology.
- `weksa-body:ruling:high-imperial-twin-syrinx` — two syrinxes an octave apart
  at rest; dense poetic layering across both voices' formants and frequencies.
- `weksa-body:ruling:high-imperial-voice-split` — low/high voice split is
  load-bearing grammar; every utterance carries both obligatory channels.
- `weksa-body:ruling:every-language-is-multichannel` — no language is text-only;
  every language renders multiple channels; text is a deterministic lossy
  projection.

**Earlier Mind rulings (2026-11-05):**
- `weksa-body:ruling:rtd-imperial-aesthetic-reading-to-ontology` (still in force)
- `weksa-body:ruling:rtd-imperial-two-axis-status` (still in force)
- `weksa-body:ruling:rtd-imperial-inverted-restraint` (still in force)
- `weksa-body:ruling:rtd-imperial-human-stylized-tract` (demoted to HTR client
  realization by the 2026-11-20 Operator rulings above)

**Implementation sequencing (`weksa-lowering`):**
- `weksa-lowering:ruling:conlang-start-answer`: Rust/GF implementation of
  `rtd-imperial` waits until English reads well and Japanese reads at all.
  Design reconciliation and AquaSynth vocal-tract prototyping can proceed
  without blocking `weksa-lowering`.

### Open operator forks
1. **Interval assignment (`#general`, 2026-12-28):** Confirm whether the
   interval between low and high voices carries **stance & path-fit appraisal**
   (recommended above) or syntactic clause relation.
2. **Species name:** Choose among `Senhara`, `Kalsuri`, `Talseri` (or steer a
   different root compound) once the sound sits right.
3. **AquaSynth imperial twin-syrinx prototype:** Coordinate with Aqua on an
   imperial `4:1` `stiffness/mass` resting-octave `.aqua` patch (scaled down
   from bird treble) so Meta can actually *hear* pure octave lock vs. `~15:8`
   ache-rub vs. pressure-detuned `xōr` before locking any names.
