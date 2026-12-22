//! Characterization ("golden master") tests for `kbmodel-core`.
//!
//! Purpose: lock in the *current* observable behavior of the analysis engine so
//! the upcoming refactor (deep analysis module, data seam, job seam, dead-code
//! prune) can prove it preserves functionality. These tests exercise the same
//! public surface a REPL or GUI adapter would use.
//!
//! The golden numbers below were captured from the implementation at the
//! "green baseline" commit using `static/language_data/english.json` and the
//! layouts under `static/layouts/english/`. If a refactor changes any of them,
//! a test here fails — that is the point. A deliberate behavior change (e.g.
//! giving S3 its own matrix, contra the design noted below) should update the
//! golden and say so in the commit message.

use kbmodel_core::analysis::Analysis;
use kbmodel_core::data_dir::DataFetch;
use kbmodel_core::hand::finger::Finger;
use kbmodel_core::hand::hand::Hand;
use kbmodel_core::language_data::LanguageData;
use kbmodel_core::layout::layout::Layout;
use kbmodel_core::stats::data_set::DataSet::{
    BIGRAM,
    CHARACTER,
    DISJOINT,
    S1,
    S2,
    S3,
    TRIGRAM,
};
use kbmodel_core::stats::predicates::Predicates;
use kbmodel_core::stats::stat_matrices::StatMatrices;
use kbmodel_core::stats::stat_type::StatTypes;
use kbmodel_core::stats::statistics::Statistics;
use std::fs::read_to_string;

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

const QWERTY: [char; 30] = [
    'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', 'a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l',
    ';', 'z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/',
];

fn static_path(rel: &str) -> String
{
    format!("{}/../static/{}", env!("CARGO_MANIFEST_DIR"), rel)
}

fn load_english() -> LanguageData
{
    let contents = read_to_string(static_path("language_data/english.json"))
        .expect("english.json must be readable relative to the crate");
    serde_json::from_str(contents.as_str()).expect("english.json must deserialize")
}

fn layout_file(name: &str) -> Layout
{
    let raw = read_to_string(static_path(&format!("layouts/english/{name}.txt")))
        .unwrap_or_else(|e| panic!("layout {name}.txt must be readable: {e}"));
    DataFetch::parse_layout(raw.as_str())
}

/// Run the real analysis pipeline through the core's `analysis` module —
/// the same seam the REPL (and later a GUI) crosses.
fn pipeline(layout: &Layout, lang: &LanguageData) -> (StatMatrices, Statistics)
{
    let analysis = Analysis::new(layout, lang, false);

    (analysis.matrices, analysis.stats)
}

/// Reference copy of the ranking recipe (formerly hardcoded at
/// kbmodel-repl/src/repl.rs:330-333, now owned by `Analysis::rank_metric`).
/// Kept so the golden tests cross-check the module's recipe against an
/// independent recomputation from the same statistics.
fn rank_metric(stats: &Statistics) -> f32
{
    let mut metric = stats.score(&[BIGRAM, DISJOINT, S1, S2, S3], &StatTypes::bigrams());
    metric += stats.score(&[TRIGRAM], &StatTypes::trigrams());
    metric
}

fn assert_close(actual: f32, expected: f32, eps: f32, ctx: &str)
{
    assert!(
        (actual - expected).abs() <= eps,
        "{ctx}: expected {expected} (±{eps}), got {actual}"
    );
}

// ---------------------------------------------------------------------------
// golden-master: end-to-end numerical behavior
// ---------------------------------------------------------------------------

#[test]
fn golden_rank_metric_per_layout()
{
    let lang = load_english();

    // (bigram-part, trigram-part, total) captured from the baseline build.
    let cases = [
        ("qwerty", 790.467_529_f32, 158.554_581_f32, 949.022_095_f32),
        ("aptv3", 576.316_833_f32, 160.893_387_f32, 737.210_205_f32),
        ("3l", 626.695_374_f32, 164.169_067_f32, 790.864_441_f32),
    ];

    for (name, big, tri, total) in cases
    {
        let layout = layout_file(name);
        let analysis = Analysis::new(&layout, &lang, false);
        let stats = &analysis.stats;

        let got_big = stats.score(&[BIGRAM, DISJOINT, S1, S2, S3], &StatTypes::bigrams());
        let got_tri = stats.score(&[TRIGRAM], &StatTypes::trigrams());

        assert_close(got_big, big, 1e-3, &format!("{name} bigram-part"));
        assert_close(got_tri, tri, 1e-3, &format!("{name} trigram-part"));
        assert_close(
            rank_metric(stats),
            total,
            1e-3,
            &format!("{name} rank metric (reference recipe)"),
        );
        assert_close(
            analysis.rank_metric(),
            total,
            1e-3,
            &format!("{name} rank metric (analysis module)"),
        );
    }

    // Relative order is part of the contract too (descending rank).
    let metric = |n: &str| Analysis::new(&layout_file(n), &lang, false).rank_metric();
    let (qw, al, tl) = (metric("qwerty"), metric("aptv3"), metric("3l"));
    assert!(qw > tl, "qwerty ({qw}) should outrank 3l ({tl})");
    assert!(tl > al, "3l ({tl}) should outrank aptv3 ({al})");
}

#[test]
fn golden_char_map_matches_raw_language_data()
{
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);
    let (matrices, _stats) = pipeline(&qwerty, &lang);

    // Every char_map entry must equal the raw character frequency for the
    // character sitting at that layout position.
    for (i, c) in qwerty.matrix.iter().enumerate()
    {
        let expected = lang.characters.get(&c.to_string()).copied().unwrap_or(0.0);
        assert_close(
            matrices.char_map[i],
            expected,
            1e-6,
            &format!("char_map[{i}] for '{c}'"),
        );
    }

    // Fingerprints of the full matrices.
    assert_close(
        matrices.char_map.iter().sum(),
        0.992_497,
        1e-4,
        "char_map sum",
    );
    assert_close(
        matrices.bigram_map.iter().sum(),
        0.988_567,
        1e-4,
        "bigram_map sum",
    );

    // Spot-check the first row against the captured golden.
    let golden_first_row = [
        0.001_013_003_2_f32,
        0.018_107_662,
        0.117_082_31,
        0.060_152_06,
        0.088_716_5,
        0.019_228_589,
        0.028_658_386,
        0.070_731_04,
        0.075_871_04,
        0.020_764_194,
    ];
    for (i, g) in golden_first_row.iter().enumerate()
    {
        assert_close(
            matrices.char_map[i],
            *g,
            1e-6,
            &format!("char_map[{i}] golden"),
        );
    }
}

#[test]
fn golden_dataset_scores()
{
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);
    let (_matrices, stats) = pipeline(&qwerty, &lang);

    assert_close(
        stats.score(&[CHARACTER], &StatTypes::columns()),
        11.964_770,
        1e-3,
        "CHARACTER dataset score",
    );
    assert_close(
        stats.score(&[BIGRAM], &StatTypes::bigrams()),
        192.098_541,
        1e-3,
        "BIGRAM dataset score",
    );
}

#[test]
fn pipeline_is_deterministic()
{
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);

    let a = Analysis::new(&qwerty, &lang, false).rank_metric();
    let b = Analysis::new(&qwerty, &lang, false).rank_metric();
    assert_close(a, b, 1e-6, "rank metric determinism");
}

#[test]
fn s3_dataset_scores_against_skip2_map_by_design()
{
    // DESIGN NOTE (owner-confirmed): statistics.rs scores S3 against
    // `skip2_map` — the same matrix S2 uses — on purpose. `skip2_map`
    // exists to carry derived data the source corpus does not contain,
    // and S3 deliberately shares S2's matrix; this is not a copy-paste
    // bug. `skip3_map` is computed and stays available, but switching S3
    // onto it would be a deliberate behavior change: this test is then
    // expected to fail and should be updated deliberately.
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);
    let (_matrices, stats) = pipeline(&qwerty, &lang);

    let s2 = stats.score(&[S2], &StatTypes::bigrams());
    let s3 = stats.score(&[S3], &StatTypes::bigrams());
    assert_close(s2, s3, 1e-6, "S2 vs S3 dataset score (skip2_map by design)");
}

#[test]
fn zero_matrices_produce_zero_score()
{
    // Invariant: with no language data folded in, every statistic is zero and
    // therefore the rank metric is zero.
    let qwerty = Layout::from(QWERTY);
    let matrices = StatMatrices::default();
    assert!(matrices.char_map.iter().all(|&v| v == 0.0));
    assert!(matrices.bigram_map.iter().all(|&v| v == 0.0));
    assert!(matrices.trigram_map.iter().all(|&v| v == 0.0));

    let mut stats = Statistics::new();
    stats.compute(&qwerty.matrix, &matrices, &false);

    assert_close(
        rank_metric(&stats),
        0.0,
        1e-6,
        "rank metric from zero matrices",
    );
    assert_close(
        stats.score(&[CHARACTER], &StatTypes::columns()),
        0.0,
        1e-6,
        "CHARACTER score from zero matrices",
    );
}

// ---------------------------------------------------------------------------
// formatting (user-facing analysis output)
// ---------------------------------------------------------------------------

#[test]
fn table_format_is_stable()
{
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);
    let (_matrices, stats) = pipeline(&qwerty, &lang);

    let once = stats.table_format();
    let twice = stats.table_format();
    assert_eq!(once, twice, "table_format must be deterministic");

    // Length fingerprint of the captured baseline.
    assert_eq!(once.len(), 2163, "table_format length changed");

    // It must still name every dataset.
    for marker in [
        "CHARACTER",
        "BIGRAM",
        "DISJOINT",
        "S1",
        "S2",
        "S3",
        "TRIGRAM",
    ]
    {
        assert!(
            once.contains(marker),
            "table_format missing dataset marker {marker}"
        );
    }
}

#[test]
fn display_is_stable()
{
    let lang = load_english();
    let qwerty = Layout::from(QWERTY);
    let (_matrices, stats) = pipeline(&qwerty, &lang);

    let once = stats.to_string();
    let twice = stats.to_string();
    assert_eq!(once, twice, "Statistics Display must be deterministic");

    assert_eq!(once.len(), 2137, "Statistics Display length changed");

    for marker in ["CHARACTER", "BIGRAM", "TRIGRAM"]
    {
        assert!(
            once.contains(marker),
            "Display missing dataset marker {marker}"
        );
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

#[test]
fn layout_from_and_index()
{
    let layout = Layout::from(QWERTY);
    assert_eq!(layout.matrix, QWERTY);
    assert_eq!(layout[0], 'q');
    assert_eq!(layout[9], 'p');
    assert_eq!(layout[10], 'a');
    assert_eq!(layout[29], '/');
}

#[test]
fn layout_display_is_three_space_separated_rows()
{
    let layout = Layout::from(QWERTY);
    let expected = "q w e r t y u i o p\na s d f g h j k l ;\nz x c v b n m , . /\n";
    assert_eq!(layout.to_string(), expected);
}

#[test]
fn parse_layout_strips_whitespace()
{
    let messy = " q  w\ne r t y\n u i o p a s\n d f g h j k l ; z x c v b n m , . / ";
    let layout = DataFetch::parse_layout(messy);
    assert_eq!(layout.matrix, QWERTY);
}

#[test]
fn parse_layout_pads_short_input_with_spaces()
{
    let layout = DataFetch::parse_layout("abc");
    let mut expected = [' '; 30];
    expected[0] = 'a';
    expected[1] = 'b';
    expected[2] = 'c';
    assert_eq!(layout.matrix, expected);
}

#[test]
fn parse_layout_matches_qwerty_file()
{
    let layout = layout_file("qwerty");
    assert_eq!(layout.matrix, QWERTY);
}

// ---------------------------------------------------------------------------
// Finger / Hand
// ---------------------------------------------------------------------------

#[test]
fn finger_from_u8_maps_columns_to_fingers()
{
    assert_eq!(Finger::from(0u8), Finger::LP);
    assert_eq!(Finger::from(1u8), Finger::LR);
    assert_eq!(Finger::from(2u8), Finger::LM);
    assert_eq!(Finger::from(3u8), Finger::LI);
    assert_eq!(Finger::from(4u8), Finger::LI);
    assert_eq!(Finger::from(5u8), Finger::RI);
    assert_eq!(Finger::from(6u8), Finger::RI);
    assert_eq!(Finger::from(7u8), Finger::RM);
    assert_eq!(Finger::from(8u8), Finger::RR);
    assert_eq!(Finger::from(9u8), Finger::RP);
}

#[test]
fn finger_hand()
{
    assert_eq!(Finger::LP.hand(), Hand::Left);
    assert_eq!(Finger::LI.hand(), Hand::Left);
    assert_eq!(Finger::RI.hand(), Hand::Right);
    assert_eq!(Finger::RP.hand(), Hand::Right);
}

#[test]
fn finger_is_bad()
{
    assert!(Finger::LP.is_bad());
    assert!(Finger::LR.is_bad());
    assert!(Finger::RR.is_bad());
    assert!(Finger::RP.is_bad());
    assert!(!Finger::LM.is_bad());
    assert!(!Finger::LI.is_bad());
    assert!(!Finger::RI.is_bad());
    assert!(!Finger::RM.is_bad());
}

#[test]
fn finger_display()
{
    assert_eq!(Finger::LP.to_string(), "left pinky");
    assert_eq!(Finger::LR.to_string(), "left ring");
    assert_eq!(Finger::LM.to_string(), "left middle");
    assert_eq!(Finger::LI.to_string(), "left index");
    assert_eq!(Finger::RI.to_string(), "right index");
    assert_eq!(Finger::RM.to_string(), "right middle");
    assert_eq!(Finger::RR.to_string(), "right ring");
    assert_eq!(Finger::RP.to_string(), "right pinky");
}

#[test]
fn hand_not_and_from_finger()
{
    assert_eq!(!Hand::Left, Hand::Right);
    assert_eq!(!Hand::Right, Hand::Left);
    assert_eq!(Hand::from(Finger::LP), Hand::Left);
    assert_eq!(Hand::from(Finger::RP), Hand::Right);
}

// ---------------------------------------------------------------------------
// StatTypes
// ---------------------------------------------------------------------------

#[test]
fn stat_types_weights()
{
    assert_eq!(StatTypes::SF_JUMP.get_weight(), 3.0);
    assert_eq!(StatTypes::SF.get_weight(), 2.2);
    assert_eq!(StatTypes::SF_SLIDE.get_weight(), 0.9);
    assert_eq!(StatTypes::LS.get_weight(), 2.2);
    assert_eq!(StatTypes::ROW_SKIP.get_weight(), 2.4);
    assert_eq!(StatTypes::SCISSOR.get_weight(), 2.6);
    assert_eq!(StatTypes::REPEAT.get_weight(), 1.0);
    assert_eq!(StatTypes::HOME_ROW.get_weight(), 0.5);
    assert_eq!(StatTypes::LITTLE.get_weight(), 1.6);
    assert_eq!(StatTypes::INDEX.get_weight(), 0.8);
}

#[test]
fn stat_types_sets()
{
    assert_eq!(StatTypes::bigrams().len(), 12);
    assert_eq!(StatTypes::trigrams().len(), 13);
    assert_eq!(StatTypes::columns().len(), 7);

    assert!(StatTypes::bigrams().contains(&StatTypes::SF));
    assert!(StatTypes::trigrams().contains(&StatTypes::REDIRECT));
    assert!(StatTypes::columns().contains(&StatTypes::HOME_ROW));
}

#[test]
fn stat_types_row_predicates()
{
    assert!(StatTypes::TOP_ROW.get_predicate_fn()(&[0]));
    assert!(StatTypes::TOP_ROW.get_predicate_fn()(&[9]));
    assert!(!StatTypes::TOP_ROW.get_predicate_fn()(&[10]));

    assert!(StatTypes::HOME_ROW.get_predicate_fn()(&[15]));
    assert!(!StatTypes::HOME_ROW.get_predicate_fn()(&[5]));

    assert!(StatTypes::BOTTOM_ROW.get_predicate_fn()(&[25]));
    assert!(!StatTypes::BOTTOM_ROW.get_predicate_fn()(&[15]));
}

#[test]
fn stat_types_column_predicates()
{
    // LITTLE: column%10 is 9 or 0
    assert!(StatTypes::LITTLE.get_predicate_fn()(&[9]));
    assert!(StatTypes::LITTLE.get_predicate_fn()(&[0]));
    assert!(StatTypes::LITTLE.get_predicate_fn()(&[19]));
    assert!(!StatTypes::LITTLE.get_predicate_fn()(&[1]));

    // RING: column%10 is 8 or 1
    assert!(StatTypes::RING.get_predicate_fn()(&[8]));
    assert!(StatTypes::RING.get_predicate_fn()(&[11]));
    assert!(!StatTypes::RING.get_predicate_fn()(&[2]));

    // MIDDLE: column%10 is 7 or 2
    assert!(StatTypes::MIDDLE.get_predicate_fn()(&[7]));
    assert!(StatTypes::MIDDLE.get_predicate_fn()(&[12]));
    assert!(!StatTypes::MIDDLE.get_predicate_fn()(&[3]));

    // INDEX: column%10 in 3..=6
    assert!(StatTypes::INDEX.get_predicate_fn()(&[3]));
    assert!(StatTypes::INDEX.get_predicate_fn()(&[6]));
    assert!(StatTypes::INDEX.get_predicate_fn()(&[13]));
    assert!(!StatTypes::INDEX.get_predicate_fn()(&[2]));
    assert!(!StatTypes::INDEX.get_predicate_fn()(&[7]));
}

// ---------------------------------------------------------------------------
// Predicates (hand-computed semantics)
// ---------------------------------------------------------------------------

#[test]
fn predicates_min_max()
{
    assert_eq!(*Predicates::min(&5, &3), 3);
    assert_eq!(*Predicates::min(&3, &5), 3);
    assert_eq!(*Predicates::min(&4, &4), 4);
    assert_eq!(*Predicates::max(&5, &3), 5);
    assert_eq!(*Predicates::max(&3, &5), 5);
    assert_eq!(*Predicates::max(&4, &4), 4);
}

#[test]
fn predicates_all_equal()
{
    assert!(Predicates::all_equal(&[7]));
    assert!(Predicates::all_equal(&[7, 7]));
    assert!(Predicates::all_equal(&[7, 7, 7]));
    assert!(!Predicates::all_equal(&[7, 8]));
    assert!(!Predicates::all_equal(&[7, 7, 8]));
}

#[test]
fn predicates_all_same_column()
{
    assert!(Predicates::all_same_column(&[3, 13, 23]));
    assert!(Predicates::all_same_column(&[5]));
    assert!(!Predicates::all_same_column(&[3, 14]));
    assert!(!Predicates::all_same_column(&[3, 13, 24]));
}

#[test]
fn predicates_row_skip()
{
    // same hand, row difference > 1
    assert!(Predicates::is_row_skip(&[0, 20]));
    assert!(Predicates::is_row_skip(&[3, 23]));
    assert!(Predicates::is_row_skip(&[0, 20, 40]));
    // row difference of exactly 1 is not a skip
    assert!(!Predicates::is_row_skip(&[3, 13]));
    // crossing hands is not a skip
    assert!(!Predicates::is_row_skip(&[3, 26]));
    // single element
    assert!(!Predicates::is_row_skip(&[5]));
}

#[test]
fn predicates_repeat()
{
    assert!(Predicates::is_repeat(&[5, 5]));
    assert!(Predicates::is_repeat(&[5, 5, 5]));
    assert!(!Predicates::is_repeat(&[5, 6]));
    assert!(!Predicates::is_repeat(&[5, 5, 6]));
    assert!(!Predicates::is_repeat(&[5]));
}

#[test]
fn predicates_same_finger_gram()
{
    assert!(Predicates::is_same_finger_gram(&[0, 10]));
    assert!(Predicates::is_same_finger_gram(&[3, 13]));
    assert!(Predicates::is_same_finger_gram(&[3, 14])); // both index columns
    assert!(Predicates::is_same_finger_gram(&[5, 15])); // both right-index columns
    assert!(!Predicates::is_same_finger_gram(&[3, 15])); // index -> right-index
    assert!(!Predicates::is_same_finger_gram(&[0, 1]));
    assert!(!Predicates::is_same_finger_gram(&[5]));
}

#[test]
fn predicates_bad_same_finger_gram()
{
    // same finger AND a row skip (a jump)
    assert!(Predicates::is_bad_same_finger_gram(&[0, 20]));
    assert!(Predicates::is_bad_same_finger_gram(&[3, 23]));
    assert!(Predicates::is_bad_same_finger_gram(&[0, 30]));
    // same finger but adjacent row is not "bad"
    assert!(!Predicates::is_bad_same_finger_gram(&[3, 13]));
}

#[test]
fn predicates_slide()
{
    // same column, row increases by exactly one
    assert!(Predicates::is_slide(&[3, 13]));
    assert!(Predicates::is_slide(&[0, 10]));
    assert!(!Predicates::is_slide(&[3, 23]));
    assert!(!Predicates::is_slide(&[3, 4]));
}
