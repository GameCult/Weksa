#!/usr/bin/env python3
"""Check Senhara suri (rtd-imperial) HTR phonotactics, collisions, and corpus notes.

Reads language-design.md, broadcast-corpus-slice-draft.md, and
panel-and-pub-corpus-slice-draft.md directly so there is no duplicate
lexicon table. Stdlib-only.
"""
from __future__ import annotations

import itertools
import pathlib
import re
import sys
import unicodedata

HERE = pathlib.Path(__file__).resolve().parent
CONSONANTS = set("tkʔsʃxhzʒnmlr")
CODAS = set("snlʔ")
SHORT_V = set("aiue")
LONG_MAP = {"ā": "a", "ī": "i", "ū": "u", "ē": "e"}
VOWELS = SHORT_V | set(LONG_MAP)
# Approved foundational minimal pairs permitted at length-stripped Levenshtein d==1.
FOUNDATIONAL_D1_ALLOWLIST = {
    frozenset(("tāl", "kāl")),
    frozenset(("kēn", "sēn")),
    frozenset(("sūri", "sēri")),
}
SPAN_SEP_RE = re.compile(r"\|\||/|;|\{[^}]*\}|\bvs\.|[()]")
ZERO_LABEL_RE = re.compile(r"∅\[([^\]]*)\]")
UNCOINED_RE = re.compile(r"\[UNCOINED:\s*([^\]]+)\]")
LOAN_RE = re.compile(r"\{([^}]*)\}")
PANEL_ALLOWED_UNCOINED = frozenset(("sing",))


def strip_len(word: str) -> str:
    return "".join(LONG_MAP.get(ch, ch) for ch in word)


def lev(a: str, b: str) -> int:
    if len(a) < len(b):
        return lev(b, a)
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def check_cvc_stem(stem: str) -> str | None:
    """Validate NFC (C)V(C) syllables with coda in {s, n, l, ʔ}, no clusters, no VV hiatus."""
    i, n = 0, len(stem)
    if not n:
        return "empty stem"
    if stem != unicodedata.normalize("NFC", stem):
        return f"not NFC normalized: {stem!r}"
    while i < n:
        if stem[i] in CONSONANTS:
            i += 1
        if i >= n or stem[i] not in VOWELS:
            return f"expected vowel at index {i} in {stem!r}"
        i += 1
        # Optional coda only if at word end or followed by a consonant onset.
        if i < n and stem[i] in CONSONANTS:
            if i + 1 == n:
                if stem[i] not in CODAS:
                    return f"illegal coda {stem[i]!r} in {stem!r}"
                i += 1
            elif stem[i + 1] in CONSONANTS:
                if stem[i] not in CODAS:
                    return f"illegal medial coda {stem[i]!r} in {stem!r}"
                i += 1
        elif i < n and stem[i] in VOWELS:
            return f"vowel hiatus {stem[i - 1]}{stem[i]} at index {i} in {stem!r}"
    return None


def parse_foundational(lang_md: str) -> list[str]:
    roots = []
    in_table = False
    for line in lang_md.splitlines():
        if line.startswith("### Core lexicon roots"):
            in_table = True
            continue
        if in_table and line.startswith("## "):
            break
        if in_table and line.startswith("| **`"):
            m = re.match(r"\|\s*\*\*`([^`]+)`\*\*", line)
            if m:
                roots.append(m.group(1))
    return roots


def parse_draft_v2(slice_md: str) -> list[str]:
    stems = []
    in_sec = False
    for line in slice_md.splitlines():
        if line.startswith("### B. Minimal draft new-root placeholders"):
            in_sec = True
            continue
        if in_sec and line.startswith("*Verification note:*"):
            break
        if in_sec and line.startswith("| **`"):
            m = re.match(r"\|\s*\*\*`([^`]+)`\*\*", line)
            if m:
                stems.append(m.group(1))
    return stems


def parse_compounds(slice_md: str) -> tuple[list[str], set[str]]:
    required: list[str] = []
    optional: set[str] = set()
    in_sec = False
    for line in slice_md.splitlines():
        if line.startswith("### A1.") or line.startswith("### A2."):
            in_sec = True
            continue
        if in_sec and (line.startswith("### B.") or line.startswith("## ")):
            in_sec = False
            continue
        if in_sec and line.startswith("| `"):
            cols = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            if len(cols) >= 2:
                found = re.findall(r"`([a-zāīūēʃʒʔ]+-[a-zāīūēʃʒʔ]+)`", cols[1])
                if not found:
                    continue
                if "derogatory" in cols[1]:
                    required.append(found[0])
                    optional.update(found[1:])
                else:
                    required.extend(found)
    return list(dict.fromkeys(required)), optional


def parse_panel_compounds(panel_md: str) -> list[str]:
    """Parse primary A1/A2 hyphenated compounds from panel-and-pub's Uncoined Slots table."""
    required: list[str] = []
    in_sec = False
    for line in panel_md.splitlines():
        if line.startswith("## Uncoined Slots Surfaced"):
            in_sec = True
            continue
        if in_sec and (line.startswith("### ") or line.startswith("## ")):
            break
        if in_sec and line.startswith("|"):
            cols = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            if len(cols) >= 4 and ("**A1**" in cols[2] or "**A2**" in cols[2]):
                m = re.match(r"`([a-zāīūēʃʒʔ]+-[a-zāīūēʃʒʔ]+)`", cols[3])
                if m:
                    required.append(m.group(1))
    return list(dict.fromkeys(required))


def _is_md_separator(line: str) -> bool:
    cols = [c.strip() for c in line.strip().strip("|").split("|")]
    return bool(cols) and all(re.fullmatch(r":?-{3,}:?", c) for c in cols)


def parse_surface_rows(
    slice_md: str, heading: str = "## Assembled Draft HTR Surface Bundles"
) -> list[tuple[str, str]]:
    rows = []
    in_sec = False
    seen_header = False
    for line in slice_md.splitlines():
        if line.startswith(heading):
            in_sec = True
            seen_header = False
            continue
        if in_sec and (line.startswith("**Surface-audit notes") or line.startswith("## ")):
            break
        if in_sec and line.startswith("|"):
            if _is_md_separator(line):
                seen_header = True
                continue
            if not seen_header:
                continue
            cols = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            if len(cols) >= 4:
                row_id = cols[0].strip("`")
                surf = cols[3].strip("`").replace(r"\|", "|")
                rows.append((row_id, surf))
    return rows


def extract_htr_spans(
    row_id: str,
    surface: str,
    known: set[str] | None = None,
    allowed_uncoined: frozenset[str] = frozenset(),
) -> tuple[list[list[str]], list[str]]:
    """Split a surface line into contiguous fluent HTR spans and validate markers."""
    errs: list[str] = []
    row_label = row_id if row_id.startswith("#") else f"#{row_id}"
    if surface != unicodedata.normalize("NFC", surface):
        errs.append(f"row {row_label}: surface is not NFC normalized")

    known_cf = {k.casefold() for k in known} if known else set()
    htr_non_ascii = set("āīūēʃʒʔ")

    # Inspect {...} loans (reject empty/nested braces, known HTR lemmas, or native HTR glyphs).
    for m in LOAN_RE.finditer(surface):
        loan = m.group(1).strip()
        if not loan:
            errs.append(f"row {row_label}: empty loan frame {{}}")
            continue
        if "{" in loan or "}" in loan:
            errs.append(f"row {row_label}: nested/malformed loan frame {{{m.group(1)}}}")
        bad_glyphs = sorted(ch for ch in loan.casefold() if ch in htr_non_ascii)
        if bad_glyphs:
            errs.append(
                f"row {row_label}: loan frame {{{loan}}} contains native HTR glyph(s) {bad_glyphs}"
            )
        if known_cf:
            if loan.casefold() in known_cf:
                errs.append(f"row {row_label}: loan frame {{{loan}}} hides known HTR token")
            else:
                for tok in (t for t in re.split(r"[\s,.;:!?()]+", loan) if t):
                    if tok.casefold() in known_cf:
                        errs.append(
                            f"row {row_label}: loan frame {{{loan}}} contains known HTR token {tok!r}"
                        )

    # Parse ∅[<stem>] generically into <stem> before checking for unknown [...] brackets.
    def _replace_zero(m: re.Match[str]) -> str:
        inner = m.group(1).strip()
        if not inner:
            errs.append(f"row {row_label}: empty grammatical zero label ∅[]")
            return " "
        return f" {inner} "

    cleaned = ZERO_LABEL_RE.sub(_replace_zero, surface)

    # Split spans at explicitly allowlisted [UNCOINED: <slot>] placeholders (e.g., panel #E1 'sing').
    if allowed_uncoined:
        def _replace_uncoined(m: re.Match[str]) -> str:
            slot = m.group(1).strip()
            if slot in allowed_uncoined:
                return " ; "
            return m.group(0)

        cleaned = UNCOINED_RE.sub(_replace_uncoined, cleaned)

    # Reject any remaining [...] brackets (including [UNCOINED...] and unknown annotations).
    for m in re.finditer(r"\[[^\]]*\]", cleaned):
        errs.append(f"row {row_label}: disallowed/unknown bracket {m.group(0)!r}")
    cleaned = re.sub(r"\[[^\]]*\]", " ", cleaned)

    # Check for unbalanced brackets/braces or bare ∅ after valid marker extraction.
    check_no_loans = LOAN_RE.sub(" ", cleaned)
    for bad in ("[", "]", "{", "}", "∅"):
        if bad in check_no_loans:
            errs.append(f"row {row_label}: stray marker {bad!r} in surface {surface!r}")

    spans: list[list[str]] = []
    for raw_span in SPAN_SEP_RE.split(cleaned):
        span = raw_span.replace("¬", " ").replace("∅", " ")
        toks = [t for t in span.split() if t]
        if toks:
            spans.append(toks)
    return spans, errs


def main() -> int:
    lang_md = (HERE / "language-design.md").read_text(encoding="utf-8")
    slice_md = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
    panel_md = (HERE / "panel-and-pub-corpus-slice-draft.md").read_text(encoding="utf-8")

    found = parse_foundational(lang_md)
    draft = parse_draft_v2(slice_md)
    all_stems = found + draft
    compounds, optional_compounds = parse_compounds(slice_md)
    panel_compounds = parse_panel_compounds(panel_md)
    rows = parse_surface_rows(slice_md)
    panel_rows = parse_surface_rows(panel_md, heading="### Assembled Draft HTR Surface Bundles")

    errors: list[str] = []

    # 0. Non-empty parser guards and source NFC check
    if lang_md != unicodedata.normalize("NFC", lang_md):
        errors.append("language-design.md is not NFC normalized")
    if slice_md != unicodedata.normalize("NFC", slice_md):
        errors.append("broadcast-corpus-slice-draft.md is not NFC normalized")
    if panel_md != unicodedata.normalize("NFC", panel_md):
        errors.append("panel-and-pub-corpus-slice-draft.md is not NFC normalized")
    if not found:
        errors.append("parser: found 0 foundational roots in language-design.md")
    if not draft:
        errors.append("parser: found 0 draft_v2 stems in broadcast-corpus-slice-draft.md")
    if not compounds:
        errors.append("parser: found 0 A1/A2 compounds in broadcast-corpus-slice-draft.md")
    if not rows:
        errors.append("parser: found 0 surface rows in broadcast-corpus-slice-draft.md")
    if not panel_compounds:
        errors.append("parser: found 0 A1/A2 compounds in panel-and-pub-corpus-slice-draft.md")
    if not panel_rows:
        errors.append("parser: found 0 surface rows in panel-and-pub-corpus-slice-draft.md")

    # 1. Syllable & phonotactics check on all stems
    for s in all_stems:
        err = check_cvc_stem(s)
        if err:
            errors.append(f"phonotactics: {s}: {err}")

    # 1b. Validate A1/A2 compound constituents against all_stems and phonotactics
    all_stems_set = set(all_stems)
    for comp in list(compounds) + sorted(optional_compounds):
        parts = comp.split("-")
        if len(parts) < 2:
            errors.append(f"compound format: {comp!r} has fewer than 2 parts")
        for part in parts:
            if part not in all_stems_set:
                errors.append(f"compound constituent {part!r} in {comp!r} not in stem inventory")
            err = check_cvc_stem(part)
            if err:
                errors.append(f"compound constituent phonotactics: {comp}:{part}: {err}")

    # 2. Consonant coverage
    used_c = {ch for s in all_stems for ch in s if ch in CONSONANTS}
    missing_c = sorted(CONSONANTS - used_c)
    if missing_c:
        errors.append(f"consonants missing: {missing_c}")

    # 3. Length-stripped Levenshtein <= 1 collisions
    d1_pairs = []
    anchors = ["sēnhāra", "sūri", "tālsēri"]
    for a, b in itertools.combinations(all_stems, 2):
        dist = lev(strip_len(a), strip_len(b))
        if dist == 0:
            errors.append(f"d==0 collision (identical length-stripped form): {a} ~ {b}")
            d1_pairs.append((a, b))
        elif dist <= 1:
            d1_pairs.append((a, b))
            if frozenset((a, b)) not in FOUNDATIONAL_D1_ALLOWLIST:
                errors.append(f"non-foundational d<=1 collision: {a} ~ {b}")
    for s in draft:
        for anc in anchors:
            if anc != s and lev(strip_len(s), strip_len(anc)) <= 1:
                errors.append(f"collision with approved name: {s} ~ {anc}")

    # 4. Ordered C1.C1 two-stem compound boundaries
    gem_counts: dict[str, int] = {}
    for a, b in itertools.product(all_stems, repeat=2):
        if a[-1] in CODAS and a[-1] == b[0]:
            k = f"{a[-1]}.{b[0]}"
            gem_counts[k] = gem_counts.get(k, 0) + 1

    # 5. Corpus coverage & surface token audit
    known = all_stems_set | set(compounds) | optional_compounds
    used_tokens: set[str] = set()
    used_compounds: set[str] = set()
    interword_gems: list[tuple[str, str, str, str]] = []
    for row_id, surf in rows:
        spans, span_errs = extract_htr_spans(row_id, surf, known)
        errors.extend(span_errs)
        for toks in spans:
            for t in toks:
                if t not in known:
                    errors.append(f"row #{row_id}: unknown HTR token {t!r}")
                used_tokens.add(t)
                if t in compounds or t in optional_compounds:
                    if t in compounds:
                        used_compounds.add(t)
                    for part in t.split("-"):
                        used_tokens.add(part)
            # Adjacent tokens within each contiguous fluent span (flagging C1.C1 contacts)
            for prev, nxt in zip(toks, toks[1:]):
                if prev[-1] in CODAS and prev[-1] == nxt[0]:
                    interword_gems.append((row_id, f"{prev[-1]}.{nxt[0]}", prev, nxt))

    # 5b. Panel-and-pub compound constituent & surface row audit (allowlisted [UNCOINED: sing] on #E1 only)
    for comp in panel_compounds:
        parts = comp.split("-")
        for part in parts:
            if part not in all_stems_set:
                errors.append(
                    f"panel compound constituent {part!r} in {comp!r} not in stem inventory"
                )
            err = check_cvc_stem(part)
            if err:
                errors.append(f"panel compound constituent phonotactics: {comp}:{part}: {err}")
    panel_known = known | set(panel_compounds)
    panel_gems: list[tuple[str, str, str, str]] = []
    for row_id, surf in panel_rows:
        allow = PANEL_ALLOWED_UNCOINED if row_id == "#E1" else frozenset()
        spans, span_errs = extract_htr_spans(row_id, surf, panel_known, allowed_uncoined=allow)
        errors.extend(span_errs)
        for toks in spans:
            for t in toks:
                if t not in panel_known:
                    errors.append(f"panel row {row_id}: unknown HTR token {t!r}")
            for prev, nxt in zip(toks, toks[1:]):
                if prev[-1] in CODAS and prev[-1] == nxt[0]:
                    panel_gems.append((row_id, f"{prev[-1]}.{nxt[0]}", prev, nxt))

    unused_found = [s for s in found if s not in used_tokens]
    unused_draft = [s for s in draft if s not in used_tokens]
    unused_comp = [c for c in compounds if c not in used_compounds]
    if unused_draft:
        errors.append(f"orphan draft_v2 stems: {unused_draft}")
    if unused_comp:
        errors.append(f"unused A1/A2 compounds: {unused_comp}")

    print(f"stems: {len(found)} foundational + {len(draft)} draft_v2 = {len(all_stems)}")
    print(f"consonants: {len(used_c)}/{len(CONSONANTS)}")
    shapes: dict[str, int] = {}
    long_v: dict[str, int] = {}
    short_v: dict[str, int] = {}
    coda_counts: dict[str, int] = {}
    for s in all_stems:
        sh = "".join(
            "C" if ch in CONSONANTS else ("V̄" if ch in LONG_MAP else ("V" if ch in SHORT_V else "?"))
            for ch in s
        )
        shapes[sh] = shapes.get(sh, 0) + 1
        for ch in s:
            if ch in LONG_MAP:
                long_v[ch] = long_v.get(ch, 0) + 1
            elif ch in SHORT_V:
                short_v[ch] = short_v.get(ch, 0) + 1
        if s[-1] in CODAS:
            coda_counts[s[-1]] = coda_counts.get(s[-1], 0) + 1
    missing_onsets = sorted(CONSONANTS - {s[0] for s in all_stems})
    print(f"templates: {dict(sorted(shapes.items(), key=lambda x: -x[1]))}")
    print(
        f"vowels: long={dict(sorted(long_v.items(), key=lambda x: -x[1]))} "
        f"short={dict(sorted(short_v.items(), key=lambda x: -x[1]))}"
    )
    print(
        f"stem-final codas: {dict(sorted(coda_counts.items(), key=lambda x: -x[1]))} | "
        f"unattested initial onsets: {missing_onsets}"
    )
    print(f"d<=1 pairs: {d1_pairs}")
    print(f"coda-final stems: {sum(1 for s in all_stems if s[-1] in CODAS)}")
    print(f"ordered C1.C1 boundaries: {sum(gem_counts.values())} {dict(sorted(gem_counts.items()))}")
    print(f"rows: {len(rows)} | compounds used: {len(used_compounds)}/{len(compounds)}")
    print(f"unused foundational: {unused_found} | orphan draft_v2: {unused_draft}")
    print(f"inter-word C1.C1 contacts: {interword_gems}")
    print(
        f"panel rows: {len(panel_rows)} | panel compounds: {len(panel_compounds)} | "
        f"panel C1.C1 contacts: {panel_gems}"
    )
    print(f"errors: {len(errors)}")
    for e in errors:
        print(f"  ERROR: {e}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
