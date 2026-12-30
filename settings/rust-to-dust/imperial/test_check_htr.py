#!/usr/bin/env python3
"""Unit tests for check_htr.py (stdlib unittest)."""
from __future__ import annotations

import contextlib
import io
import pathlib
import sys
import unicodedata
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_htr  # noqa: E402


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
    def test_valid_zero_label_and_loan_frame(self) -> None:
        spans, errs = check_htr.extract_htr_spans(
            "1",
            "tēʃi {Sion} zāla || ∅[nūl] tūru",
            known={"tēʃi", "zāla", "nūl", "tūru"},
        )
        self.assertEqual(errs, [])
        # Loan frames split contiguous fluent spans so C1.C1 checks do not cross them.
        self.assertEqual(spans, [["tēʃi"], ["zāla"], ["nūl", "tūru"]])

    def test_refuses_bad_zero_and_unknown_brackets(self) -> None:
        _, errs = check_htr.extract_htr_spans("1", "∅[] tēʃi", known={"tēʃi"})
        self.assertTrue(any("empty grammatical zero" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("2", "∅ tēʃi", known={"tēʃi"})
        self.assertTrue(any("stray marker '∅'" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("3", "[UNCOINED: sing] tēʃi", known={"tēʃi"})
        self.assertTrue(any("disallowed/unknown bracket" in e for e in errs), errs)

    def test_refuses_loan_leaks_and_malformed_braces(self) -> None:
        known = {"zāla", "mēla"}
        _, errs = check_htr.extract_htr_spans("1", "{}", known=known)
        self.assertTrue(any("empty loan frame" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("2", "{a {b}}", known=known)
        self.assertTrue(any("nested/malformed" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("3", "{sūri}", known=known)
        self.assertTrue(any("native HTR glyph" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("4", "{ZĀLA}", known=known)
        self.assertTrue(any("hides known HTR token" in e for e in errs), errs)

        _, errs = check_htr.extract_htr_spans("5", "{foo, zāla!}", known=known)
        self.assertTrue(any("contains known HTR token" in e for e in errs), errs)


class LiveCorpusTests(unittest.TestCase):
    def test_live_check_htr_passes(self) -> None:
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(check_htr.main(), 0)


if __name__ == "__main__":
    unittest.main()
