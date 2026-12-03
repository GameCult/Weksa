//! What a score counts: chrF and the meaning cosine of the whole lowered
//! output against the whole reference. Nothing is deleted, hidden or replaced
//! before either is read, and the scorer takes no input from a packet, so no
//! text the output carries can raise a score except by resembling the
//! reference. No door judges text; the diagnostics report. The round path
//! (`aggregate`, `leak_diagnostic`) reads Train and Validation only.

mod chrf;
mod diagnostics;
mod embed;
mod words;

use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use chrf::{CHRF_VERSION, chrf};
pub use diagnostics::{OrderCoverage, PairChrf, SplitLeak, WorstItem, leak_diagnostic};
pub use embed::{Embedder, OllamaEmbedder, cosine};

use crate::corpus::CorpusItem;
use crate::split::{Split, SplitScheme};

/// One reference/output pair; both are scored whole.
pub struct ScoreInput<'a> {
    pub reference: &'a str,
    pub output: &'a str,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ItemScore {
    /// chrF of the output against the reference.
    pub chrf: f64,
    /// Embedding cosine of the output and the reference; `None` when either
    /// is empty after trimming.
    pub meaning: Option<f64>,
}

pub struct Scorer<E: Embedder> {
    embedder: E,
}

/// Every vector has one nonzero length and a nonzero norm.
fn check_vectors(vectors: &[Vec<f32>]) -> Result<()> {
    let dim = vectors.first().map_or(0, Vec::len);
    for vector in vectors {
        ensure!(
            dim > 0 && vector.len() == dim,
            "embedder returned vectors of length {} and {}",
            dim,
            vector.len()
        );
        let norm: f64 = vector.iter().map(|x| f64::from(*x).powi(2)).sum();
        ensure!(
            norm > 0.0 && norm.is_finite(),
            "embedder returned a zero or non-finite vector"
        );
    }
    Ok(())
}

impl<E: Embedder> Scorer<E> {
    pub fn new(embedder: E) -> Self {
        Self { embedder }
    }

    pub fn embedder(&self) -> &E {
        &self.embedder
    }

    /// Scores every input with one embed call; the caller chunks `inputs`.
    /// Errs when the embedder's vectors disagree in length or are empty or zero.
    pub fn score(&self, inputs: &[ScoreInput<'_>]) -> Result<Vec<ItemScore>> {
        let mut texts: Vec<&str> = Vec::new();
        let slots: Vec<Option<usize>> = inputs
            .iter()
            .map(|input| {
                if input.output.trim().is_empty() || input.reference.trim().is_empty() {
                    return None;
                }
                texts.push(input.reference);
                texts.push(input.output);
                Some(texts.len() - 2)
            })
            .collect();
        let vectors = self.embedder.embed(&texts)?;
        ensure!(
            vectors.len() == texts.len(),
            "embedder returned {} vectors for {} texts",
            vectors.len(),
            texts.len()
        );
        check_vectors(&vectors)?;
        Ok(inputs
            .iter()
            .zip(slots)
            .map(|(input, slot)| ItemScore {
                chrf: chrf(input.output, input.reference),
                meaning: slot.map(|i| cosine(&vectors[i], &vectors[i + 1])),
            })
            .collect())
    }
}

/// Mean scores of one derived split.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SplitMean {
    pub count: usize,
    /// `None` when the split has no items.
    pub chrf: Option<f64>,
    /// Mean over the items that have a meaning score; `None` when none do.
    pub meaning: Option<f64>,
}

/// The round readings a round record may hold. The scorer decides when Test
/// can be read, by type: `Aggregate` has no Test field.
///
/// ```
/// let agg = weksa::score::aggregate(&[]);
/// let _ = agg.validation;
/// ```
///
/// ```compile_fail
/// let agg = weksa::score::aggregate(&[]);
/// let _ = agg.test;
/// ```
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Aggregate {
    pub train: SplitMean,
    pub validation: SplitMean,
}

/// The scores of the items read in split `want`, in list order.
fn scores_in<'a>(scored: &'a [(&CorpusItem, ItemScore)], want: Split) -> Vec<&'a ItemScore> {
    scored
        .iter()
        .filter(|(item, _)| SplitScheme::V1.live(item) == Some(want))
        .map(|(_, score)| score)
        .collect()
}

/// The mean of the scores of the items read in split `want`.
fn split_mean(scored: &[(&CorpusItem, ItemScore)], want: Split) -> SplitMean {
    let of = scores_in(scored, want);
    let average = |values: Vec<f64>| {
        (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
    };
    SplitMean {
        count: of.len(),
        chrf: average(of.iter().map(|s| s.chrf).collect()),
        meaning: average(of.iter().filter_map(|s| s.meaning).collect()),
    }
}

/// Groups scores by the split each item is read in. Items read in no split
/// (withdrawn, or model-written in a Test group) are counted nowhere.
pub fn aggregate(scored: &[(&CorpusItem, ItemScore)]) -> Aggregate {
    Aggregate {
        train: split_mean(scored, Split::Train),
        validation: split_mean(scored, Split::Validation),
    }
}

/// The Validation items' scores in list order, numbers only: no key, no text.
/// A refused item arrives scored 0 and keeps its position.
pub fn validation_items(scored: &[(&CorpusItem, ItemScore)]) -> Vec<ItemScore> {
    scores_in(scored, Split::Validation).into_iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::split::fixture::{group_in, item};

    const HELD_OUT: &str = "extraordinary lighthouse keepers whispered unforgettable stories throughout midnight thunderstorms before surrendering peacefully";
    const UNRELATED: &str = "harbor ledgers record ordinary tides";

    fn score(chrf: f64, meaning: Option<f64>) -> ItemScore {
        ItemScore { chrf, meaning }
    }

    fn in_split(key: &str, text: &str, split: Split, model: bool) -> CorpusItem {
        item(key, text, &group_in(split), model)
    }

    #[test]
    fn validation_items_keeps_validation_only_in_order() {
        let train = in_split("item:t:1", UNRELATED, Split::Train, false);
        let first = in_split("item:v:1", "first words", Split::Validation, false);
        let refused = in_split("item:v:2", "second words", Split::Validation, false);
        let last = in_split("item:v:3", "third words", Split::Validation, false);
        let mut gone = in_split("item:v:4", "withdrawn words", Split::Validation, false);
        gone.withdrawn = true;
        let test = in_split("item:c:1", HELD_OUT, Split::Test, false);
        let scored = [
            (&train, score(10.0, Some(0.1))),
            (&first, score(40.0, Some(0.4))),
            (&test, score(60.0, Some(0.6))),
            (&refused, score(0.0, Some(0.0))),
            (&gone, score(90.0, Some(0.9))),
            (&last, score(80.0, None)),
        ];
        let got = validation_items(&scored);
        assert_eq!(
            got,
            [score(40.0, Some(0.4)), score(0.0, Some(0.0)), score(80.0, None)]
        );
        assert_eq!(got.len(), aggregate(&scored).validation.count);
    }
}
