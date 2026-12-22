//! The deep analysis module: the single home for turning a [`Layout`] plus a
//! [`LanguageData`] corpus into structured results.
//!
//! This is the seam every front-end crosses. The REPL — and later a desktop
//! GUI — becomes a thin adapter: parse input, call into here, render the
//! results. Keeping the wiring (frequency matrices → per-dataset statistics →
//! the ranking recipe) in one place means a caller never reimplements domain
//! logic, and the ranking recipe lives in exactly one spot.
//!
//! The interface is synchronous. The pipeline currently uses a fake-async
//! executor internally; replacing that with a real, cancellable job is a
//! separate concern that does not change this interface.

use crate::language_data::LanguageData;
use crate::layout::layout::Layout;
use crate::stats::data_set::DataSet::{
    BIGRAM,
    DISJOINT,
    S1,
    S2,
    S3,
    TRIGRAM,
};
use crate::stats::stat_matrices::StatMatrices;
use crate::stats::stat_type::StatTypes;
use crate::stats::statistics::Statistics;
use futures::executor::block_on;

/// The structured result of analyzing one layout against one language corpus.
///
/// Both halves are exposed: [`Analysis::stats`] is what a view renders, and
/// [`Analysis::matrices`] is the underlying frequency data it was folded from.
pub struct Analysis
{
    pub matrices: StatMatrices,
    pub stats: Statistics,
}

impl Analysis
{
    /// Run the full analysis pipeline for `layout` against `lang`:
    /// build the frequency matrices, then fold the per-dataset statistics from
    /// them. `allow_punctuation` selects whether punctuation positions and
    /// grams participate.
    pub fn new(layout: &Layout, lang: &LanguageData, allow_punctuation: bool) -> Self
    {
        let mut matrices = StatMatrices::default();
        block_on(matrices.compute(layout, lang));

        let mut stats = Statistics::new();
        block_on(stats.compute(&layout.matrix, &matrices, &allow_punctuation));

        Self { matrices, stats }
    }

    /// The ranking recipe, in one place: the weighted bigram-family datasets
    /// plus the trigram dataset, each scaled by its stat-type weight. A higher
    /// metric means more strain.
    pub fn rank_metric(&self) -> f32
    {
        let mut metric = self
            .stats
            .score(&[BIGRAM, DISJOINT, S1, S2, S3], &StatTypes::bigrams());

        metric += self.stats.score(&[TRIGRAM], &StatTypes::trigrams());

        metric
    }
}
