#!/usr/bin/env python3
"""Check Senhara suri (rtd-imperial) HTR phonotactics, collisions, and corpus notes.

Reads language-design.md and broadcast-corpus-slice-draft.md directly so there is
no duplicate lexicon table. Stdlib-only.
"""
from __future__ import annotations

import itertools
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
CONSONANTS = set("tkʔsʃxhzʒnmlr")
CODAS = set("snlʔ")
SHORT_V = set("aiue")
LONG_MAP = {"ā": "a", "ī": "i", "ū": "u", "ē": "e"}
VOWELS = SHORT_V | set(LONG_MAP)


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
    """Validate (C)V(C) syllables with coda in {s, n, l, ʔ} and no clusters."""
    i, n = 0, len(stem)
    if not n:
        return "empty stem"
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


def parse_surface_rows(slice_md: str) -> list[tuple[str, str]]:
    rows = []
    in_sec = False
    for line in slice_md.splitlines():
        if line.startswith("## Assembled Draft HTR Surface Bundles"):
            in_sec = True
            continue
        if in_sec and line.startswith("**Surface-audit notes"):
            break
        if in_sec and re.match(r"^\|\s*\d+[ab]?\s*\|", line):
            cols = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            if len(cols) >= 4:
                surf = cols[3].strip("`").replace(r"\|", "|")
                rows.append((cols[0], surf))
    return rows


def extract_htr_tokens(surface: str) -> list[str]:
    # Preserve explicit grammatical zero label ∅[nūl] before stripping annotations.
    s = surface.replace("∅[nūl]", " nūl ")
    s = re.sub(r"\{[^}]*\}", " ", s)
    s = re.sub(r"\[[^\]]*\]", " ", s)
    s = s.replace("∅", " ").replace("¬", " ").replace("||", " ").replace(";", " ")
    s = s.replace("(", " ").replace(")", " ").replace("/", " ").replace("vs.", " ")
    return [t for t in s.split() if t]


def main() -> int:
    lang_md = (HERE / "language-design.md").read_text(encoding="utf-8")
    slice_md = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")

    found = parse_foundational(lang_md)
    draft = parse_draft_v2(slice_md)
    all_stems = found + draft
    compounds, optional_compounds = parse_compounds(slice_md)
    rows = parse_surface_rows(slice_md)

    errors: list[str] = []

    # 1. Syllable & phonotactics check on all stems
    for s in all_stems:
        err = check_cvc_stem(s)
        if err:
            errors.append(f"phonotactics: {s}: {err}")

    # 2. Consonant coverage
    used_c = {ch for s in all_stems for ch in s if ch in CONSONANTS}
    missing_c = sorted(CONSONANTS - used_c)
    if missing_c:
        errors.append(f"consonants missing: {missing_c}")

    # 3. Length-stripped Levenshtein <= 1 collisions
    d1_pairs = []
    anchors = ["sēnhāra", "sūri", "tālsēri"]
    for a, b in itertools.combinations(all_stems, 2):
        if lev(strip_len(a), strip_len(b)) <= 1:
            d1_pairs.append((a, b))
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
    known = set(all_stems) | set(compounds) | optional_compounds
    used_tokens: set[str] = set()
    used_compounds: set[str] = set()
    interword_gems: list[tuple[str, str, str, str]] = []
    for row_id, surf in rows:
        toks = extract_htr_tokens(surf)
        for t in toks:
            if t not in known:
                errors.append(f"row #{row_id}: unknown HTR token {t!r}")
            used_tokens.add(t)
            if t in compounds:
                used_compounds.add(t)
                for part in t.split("-"):
                    used_tokens.add(part)
        # Adjacent tokens across the whole utterance (flagging C1.C1 contacts)
        for prev, nxt in zip(toks, toks[1:]):
            if prev[-1] in CODAS and prev[-1] == nxt[0]:
                interword_gems.append((row_id, f"{prev[-1]}.{nxt[0]}", prev, nxt))

    unused_found = [s for s in found if s not in used_tokens]
    unused_draft = [s for s in draft if s not in used_tokens]
    unused_comp = [c for c in compounds if c not in used_compounds]
    if unused_draft:
        errors.append(f"orphan draft_v2 stems: {unused_draft}")
    if unused_comp:
        errors.append(f"unused A1/A2 compounds: {unused_comp}")

    print(f"stems: {len(found)} foundational + {len(draft)} draft_v2 = {len(all_stems)}")
    print(f"consonants: {len(used_c)}/{len(CONSONANTS)}")
    print(f"d<=1 pairs: {d1_pairs}")
    print(f"coda-final stems: {sum(1 for s in all_stems if s[-1] in CODAS)}")
    print(f"ordered C1.C1 boundaries: {sum(gem_counts.values())} {dict(sorted(gem_counts.items()))}")
    print(f"rows: {len(rows)} | compounds used: {len(used_compounds)}/{len(compounds)}")
    print(f"unused foundational: {unused_found} | orphan draft_v2: {unused_draft}")
    print(f"inter-word C1.C1 contacts: {interword_gems}")
    print(f"errors: {len(errors)}")
    for e in errors:
        print(f"  ERROR: {e}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
