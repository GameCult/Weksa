//! The train/validation/test split is derived from an item's group and nothing
//! else. No stored assignment exists, so no writer can reassign one. An item is
//! read in its live split. The round path (round records, prompts, `aggregate`,
//! `leak_diagnostic`) reads Train and Validation and excludes Test. Operator
//! tools (`weksa corpus dump`, `weksa score`, `CorpusStore`) read corpus text
//! of any split; that is not gated here.

use crate::corpus::{CorpusItem, Source};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    Train,
    Validation,
    Test,
}

/// A scheme is a constant; a new scheme is a new variant, never a reassignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitScheme {
    V1,
}

pub const fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_fold(0xcbf2_9ce4_8422_2325, bytes)
}

/// FNV-1a 64 of the parts, each preceded by its length as eight little-endian
/// bytes, so no two different splits of the same bytes share a digest.
pub const fn fnv1a64_of(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut p = 0;
    while p < parts.len() {
        h = fnv1a64_fold(h, &(parts[p].len() as u64).to_le_bytes());
        h = fnv1a64_fold(h, parts[p]);
        p += 1;
    }
    h
}

const fn fnv1a64_fold(mut h: u64, bytes: &[u8]) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    h
}

/// 16 lowercase hex digits, zero-padded: how a digest is written everywhere.
pub(crate) fn hex16(n: u64) -> String {
    format!("{n:016x}")
}

impl SplitScheme {
    /// 0..100, FNV-1a 64 of `weksa-split-v1:` + group, mod 100.
    pub fn bucket(self, group: &str) -> u64 {
        match self {
            SplitScheme::V1 => fnv1a64(format!("weksa-split-v1:{group}").as_bytes()) % 100,
        }
    }

    /// <40 Train, <80 Validation, else Test.
    pub fn of_bucket(self, bucket: u64) -> Split {
        match self {
            SplitScheme::V1 if bucket < 40 => Split::Train,
            SplitScheme::V1 if bucket < 80 => Split::Validation,
            SplitScheme::V1 => Split::Test,
        }
    }

    /// The split of an item: its group's, except that a model-written item of a
    /// test group is in no split. It is never moved to train: a model line of
    /// the test meaning would teach the test.
    pub fn split(self, item: &CorpusItem) -> Option<Split> {
        match self.of_bucket(self.bucket(&item.group)) {
            Split::Test if matches!(item.source, Source::ModelWritten { .. }) => None,
            split => Some(split),
        }
    }

    /// The split an item is read in; a withdrawn item is read in none.
    pub fn live(self, item: &CorpusItem) -> Option<Split> {
        if item.withdrawn {
            None
        } else {
            self.split(item)
        }
    }
}

/// Item builders for the unit tests that live in `src`: the twins of
/// `tests/common`'s `group_in_bucket`, `item_in`, `cast` and `model`.
#[cfg(test)]
pub(crate) mod fixture {
    use super::{Split, SplitScheme};
    use crate::corpus::{CorpusItem, ModelFamily, Source};
    use crate::packet::EntityId;

    /// The first group `g<i>` whose V1 bucket is in `split`.
    pub(crate) fn group_in(split: Split) -> String {
        (0..100_000)
            .map(|i| format!("g{i}"))
            .find(|g| SplitScheme::V1.of_bucket(SplitScheme::V1.bucket(g)) == split)
            .unwrap()
    }

    pub(crate) fn item(key: &str, text: &str, group: &str, model_written: bool) -> CorpusItem {
        let source = if model_written {
            Source::ModelWritten {
                family: ModelFamily::Unrecorded,
                generator: None,
                prompt_digest: None,
            }
        } else {
            Source::CastAuthored {
                persona: "nibu".into(),
                fixture: "f.yaml".into(),
                author: "Ada Writer".into(),
            }
        };
        CorpusItem {
            id: key.into(),
            text: text.into(),
            language: "en-US".into(),
            speaker: EntityId::parse("entity:nibu").unwrap(),
            names: vec![],
            names_by: None,
            group: group.into(),
            prior_turns: vec![],
            source,
            admitted_on: "2026-10-29".into(),
            supersedes: None,
            withdrawn: false,
        }
    }
}
