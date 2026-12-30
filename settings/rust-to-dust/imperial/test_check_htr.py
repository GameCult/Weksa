#!/usr/bin/env python3
"""Unit and mutation-guard tests for check_htr.py (stdlib unittest)."""
from __future__ import annotations

import contextlib
import io
import pathlib
import sys
import tempfile
import unicodedata
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_htr  # noqa: E402


def _run_main_in_copy(
    lang_text: str | None = None,
    slice_text: str | None = None,
    panel_text: str | None = None,
) -> tuple[int, str]:
    orig_lang = (HERE / "language-design.md").read_text(encoding="utf-8")
    orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
    orig_panel = (HERE / "panel-and-pub-corpus-slice-draft.md").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as tmp:
        tmp_path = pathlib.Path(tmp)
        (tmp_path / "language-design.md").write_text(
            orig_lang if lang_text is None else lang_text, encoding="utf-8"
        )
        (tmp_path / "broadcast-corpus-slice-draft.md").write_text(
            orig_slice if slice_text is None else slice_text, encoding="utf-8"
        )
        (tmp_path / "panel-and-pub-corpus-slice-draft.md").write_text(
            orig_panel if panel_text is None else panel_text, encoding="utf-8"
        )
        buf = io.StringIO()
        with mock.patch.object(check_htr, "HERE", tmp_path), contextlib.redirect_stdout(buf):
            rc = check_htr.main()
        return rc, buf.getvalue()


class PhonotacticsTests(unittest.TestCase):
    def test_valid_cvc_and_cvcv_stems(self) -> None:
        for stem in ("sēn", "hāra", "sūri", "tāl", "kīʔ", "lāʃa", "nēʔu", "xūs"):
            self.assertIsNone(check_htr.check_cvc_stem(stem), stem)

    def test_refuses_empty_and_non_nfc(self) -> None:
        self.assertIn("empty", check_htr.check_cvc_stem("") or "")
        nfd = unicodedata.normalize("NFD", "sēn")
        self.assertIn("NFC", check_htr.check_cvc_stem(nfd) or "")

    def test_refuses_illegal_coda_cluster_and_hiatus(self) -> None:
        self.assertIn("illegal coda", check_htr.check_cvc_stem("tār") or "")
        self.assertIn("illegal medial coda", check_htr.check_cvc_stem("tākrā") or "")
        self.assertIn("vowel hiatus", check_htr.check_cvc_stem("auralian") or "")
        self.assertIn("vowel hiatus", check_htr.check_cvc_stem("eureka") or "")
        self.assertIn("expected vowel", check_htr.check_cvc_stem("strā") or "")


class DistanceTests(unittest.TestCase):
    def test_strip_len_and_levenshtein(self) -> None:
        self.assertEqual(check_htr.strip_len("sēnhāra"), "senhara")
        self.assertEqual(check_htr.lev("tal", "kal"), 1)
        self.assertEqual(check_htr.lev("suri", "seri"), 1)
        self.assertEqual(check_htr.lev("sura", "sura"), 0)


class ExtractSpansTests(unittest.TestCase):
    def test_valid_zero_label_loan_split_and_separators(self) -> None:
        spans, errs = check_htr.extract_htr_spans(
            "1",
            "tēʃi {Sion} zāla || ∅[nūl] tūru / mēla; lāʃa vs. kēn",
            known={"tēʃi", "zāla", "nūl", "tūru", "mēla", "lāʃa", "kēn"},
        )
        self.assertEqual(errs, [])
        # Loan frames and /, ;, vs. must split fluent spans so C1.C1 checks do not cross them.
        self.assertEqual(
            spans,
            [["tēʃi"], ["zāla"], ["nūl", "tūru"], ["mēla"], ["lāʃa"], ["kēn"]],
        )

    def test_refuses_bad_zero_and_unknown_brackets(self) -> None:
        _, errs = check_htr.extract_htr_spans("1", "∅[] tēʃi", known={"tēʃi"})
        self.assertTrue(any("empty grammatical zero" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("2", "∅ tēʃi", known={"tēʃi"})
        self.assertTrue(any("stray marker '∅'" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("3", "[UNCOINED: sing] tēʃi", known={"tēʃi"})
        self.assertTrue(any("disallowed/unknown bracket" in e for e in errs), errs)

        spans, errs = check_htr.extract_htr_spans(
            "#E1",
            "tāl [UNCOINED: sing] lūra || ∅[rūn]",
            known={"tāl", "lūra", "rūn"},
            allowed_uncoined=frozenset(("sing",)),
        )
        self.assertEqual(errs, [])
        # [UNCOINED: sing] must split spans so tāl and lūra never form a false l.l contact.
        self.assertEqual(spans, [["tāl"], ["lūra"], ["rūn"]])

        _, errs = check_htr.extract_htr_spans(
            "#E1",
            "tāl-mēla [UNCOINED: other] || ∅[rūn]",
            known={"tāl-mēla", "rūn"},
            allowed_uncoined=frozenset(("sing",)),
        )
        self.assertTrue(any("row #E1: disallowed/unknown bracket" in e for e in errs), errs)

    def test_refuses_loan_leaks_casefolded_macron_and_malformed_braces(self) -> None:
        known = {"zāla", "mēla"}
        _, errs = check_htr.extract_htr_spans("1", "{}", known=known)
        self.assertTrue(any("empty loan frame" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("2", "{a {b}}", known=known)
        self.assertTrue(any("nested/malformed" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("3", "{sūri}", known=known)
        self.assertTrue(any("native HTR glyph" in e for e in errs), errs)

        # Uppercase macron outside known tests loan.casefold() glyph check directly.
        _, errs = check_htr.extract_htr_spans("3b", "{SŪon}", known=known)
        self.assertTrue(any("native HTR glyph" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("4", "{ZĀLA}", known=known)
        self.assertTrue(any("hides known HTR token" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("5", "{foo, zāla!}", known=known)
        self.assertTrue(any("contains known HTR token" in e for e in errs), errs)


class ParserAndMainMutationTests(unittest.TestCase):
    def test_parse_surface_rows_accepts_non_numeric_ids(self) -> None:
        md = (
            "## Assembled Draft HTR Surface Bundles\n"
            "| ID | Event | Frame | Surface |\n"
            "|---|---|---|---|\n"
            "| 13c | Extra | [direct] | `tēʃi mēla` |\n"
            "| E1 | Ending | [rūn] | `rūn` |\n"
            "**Surface-audit notes:** done\n"
        )
        rows = check_htr.parse_surface_rows(md)
        self.assertEqual(rows, [("13c", "tēʃi mēla"), ("E1", "rūn")])

    def test_main_catches_d1_and_d0_collisions(self) -> None:
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")

        mut_d1 = orig_slice.replace("| **`zāla`**", "| **`kēna`**", 1)
        self.assertNotEqual(mut_d1, orig_slice)
        rc, out = _run_main_in_copy(slice_text=mut_d1)
        self.assertEqual(rc, 1, out)
        self.assertIn("non-foundational d<=1 collision: kēn ~ kēna", out)

        mut_d0 = orig_slice.replace("| **`zāla`**", "| **`hāra`**", 1)
        self.assertNotEqual(mut_d0, orig_slice)
        rc, out = _run_main_in_copy(slice_text=mut_d0)
        self.assertEqual(rc, 1, out)
        self.assertIn("d==0 collision (identical length-stripped form): hāra ~ hāra", out)

    def test_main_catches_unknown_compound_constituent(self) -> None:
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
        mut = orig_slice.replace("`kāl-mēla`", "`kāl-blarg`", 1)
        self.assertNotEqual(mut, orig_slice)
        rc, out = _run_main_in_copy(slice_text=mut)
        self.assertEqual(rc, 1, out)
        self.assertIn("compound constituent 'blarg' in 'kāl-blarg' not in stem inventory", out)

    def test_main_catches_empty_parser_guards(self) -> None:
        orig_lang = (HERE / "language-design.md").read_text(encoding="utf-8")
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")

        rc, out = _run_main_in_copy(
            lang_text=orig_lang.replace("### Core lexicon roots", "### Drifted roots", 1)
        )
        self.assertEqual(rc, 1, out)
        self.assertIn("parser: found 0 foundational roots", out)

        for heading, expected in (
            ("### B. Minimal draft new-root placeholders", "parser: found 0 draft_v2 stems"),
            ("### A1.", "parser: found 0 A1/A2 compounds"),
            ("## Assembled Draft HTR Surface Bundles", "parser: found 0 surface rows"),
        ):
            mut = orig_slice.replace(heading, "### Drifted Heading")
            if heading == "### A1.":
                mut = mut.replace("### A2.", "### Drifted A2")
            self.assertNotEqual(mut, orig_slice, heading)
            rc, out = _run_main_in_copy(slice_text=mut)
            self.assertEqual(rc, 1, out)
            self.assertIn(expected, out)

    def test_main_marks_unknown_template_char_with_question_mark(self) -> None:
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
        mut = orig_slice.replace("| **`zāla`**", "| **`qāla`**", 1)
        self.assertNotEqual(mut, orig_slice)
        rc, out = _run_main_in_copy(slice_text=mut)
        self.assertEqual(rc, 1, out)
        self.assertIn("?V̄CV", out)

    def test_main_catches_nfd_input_file(self) -> None:
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
        nfd_slice = unicodedata.normalize("NFD", orig_slice)
        self.assertNotEqual(nfd_slice, orig_slice)
        rc, out = _run_main_in_copy(slice_text=nfd_slice)
        self.assertEqual(rc, 1, out)
        self.assertIn("broadcast-corpus-slice-draft.md is not NFC normalized", out)

    def test_main_checks_panel_slice_guards_and_tokens(self) -> None:
        orig_panel = (HERE / "panel-and-pub-corpus-slice-draft.md").read_text(encoding="utf-8")

        rc, out = _run_main_in_copy(
            panel_text=orig_panel.replace(
                "### Assembled Draft HTR Surface Bundles", "### Drifted Panel Heading", 1
            )
        )
        self.assertEqual(rc, 1, out)
        self.assertIn("parser: found 0 surface rows in panel-and-pub-corpus-slice-draft.md", out)

        mut_tok = orig_panel.replace(
            "`rēna-hāra \\|\\| kēn; hāra \\|\\| ∅[nūl]`",
            "`blarg-hāra \\|\\| kēn; hāra \\|\\| ∅[nūl]`",
            1,
        )
        self.assertNotEqual(mut_tok, orig_panel)
        rc, out = _run_main_in_copy(panel_text=mut_tok)
        self.assertEqual(rc, 1, out)
        self.assertIn("panel row #P4: unknown HTR token 'blarg-hāra'", out)

        mut_uncoined = orig_panel.replace(
            "`nēʔu-lāʃa tūru \\|\\|",
            "`nēʔu-lāʃa [UNCOINED: sing] tūru \\|\\|",
            1,
        )
        self.assertNotEqual(mut_uncoined, orig_panel)
        rc, out = _run_main_in_copy(panel_text=mut_uncoined)
        self.assertEqual(rc, 1, out)
        self.assertIn("row #P1: disallowed/unknown bracket '[UNCOINED: sing]'", out)

        # P1: NFD panel file
        nfd_panel = unicodedata.normalize("NFD", orig_panel)
        self.assertNotEqual(nfd_panel, orig_panel)
        rc, out = _run_main_in_copy(panel_text=nfd_panel)
        self.assertEqual(rc, 1, out)
        self.assertIn("panel-and-pub-corpus-slice-draft.md is not NFC normalized", out)

        # P2: drifted Uncoined Slots Surfaced heading -> empty panel-compounds guard
        rc, out = _run_main_in_copy(
            panel_text=orig_panel.replace(
                "## Uncoined Slots Surfaced", "## Drifted Panel Slots", 1
            )
        )
        self.assertEqual(rc, 1, out)
        self.assertIn("parser: found 0 A1/A2 compounds in panel-and-pub-corpus-slice-draft.md", out)

        # P4: unknown constituent in panel compound table
        mut_pcomp = orig_panel.replace("`tāl-mēla`", "`kāl-blarg`", 1)
        self.assertNotEqual(mut_pcomp, orig_panel)
        rc, out = _run_main_in_copy(panel_text=mut_pcomp)
        self.assertEqual(rc, 1, out)
        self.assertIn("panel compound constituent 'blarg' in 'kāl-blarg' not in stem inventory", out)

        # P6: panel-only compound must not leak into broadcast known set
        orig_slice = (HERE / "broadcast-corpus-slice-draft.md").read_text(encoding="utf-8")
        mut_leak = orig_slice.replace("kēn-sēn nēʔu", "tāl-mēla nēʔu", 1)
        self.assertNotEqual(mut_leak, orig_slice)
        rc, out = _run_main_in_copy(slice_text=mut_leak)
        self.assertEqual(rc, 1, out)
        self.assertIn("unknown HTR token 'tāl-mēla'", out)

        # P7: adjacent coda-onset C1.C1 contact reported in panel C1.C1 contacts
        mut_gem = orig_panel.replace(
            "`nēʔu-lāʃa tūru \\|\\|",
            "`nēʔu-lāʃa tāl lūra \\|\\|",
            1,
        )
        self.assertNotEqual(mut_gem, orig_panel)
        rc, out = _run_main_in_copy(panel_text=mut_gem)
        self.assertEqual(rc, 0, out)
        self.assertIn("('#P1', 'l.l', 'tāl', 'lūra')", out)


class LiveCorpusTests(unittest.TestCase):
    def test_live_check_htr_passes(self) -> None:
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            self.assertEqual(check_htr.main(), 0)
        self.assertIn("stem-final codas:", buf.getvalue())


if __name__ == "__main__":
    unittest.main()
