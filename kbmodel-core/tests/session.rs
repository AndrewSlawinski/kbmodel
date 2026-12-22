//! Tests for the data seam: `Session` loads once, reports IO failures
//! as results instead of panics, and feeds the analysis module — from
//! the real filesystem or from in-memory fixtures.

use kbmodel_core::analysis::Analysis;
use kbmodel_core::language_data::LanguageData;
use kbmodel_core::layout::layout::Layout;
use kbmodel_core::session::{
    Session,
    SessionError,
};
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::{
    Path,
    PathBuf,
};

fn static_dir() -> PathBuf
{
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../static")
}

#[test]
fn load_reads_every_layout_and_the_language_once()
{
    let session = Session::load(&static_dir(), "english").expect("static/ must load");

    // Every .txt under static/layouts/english is loaded, keyed by stem.
    let dir_count = std::fs::read_dir(static_dir().join("layouts/english"))
        .expect("layouts/english must exist")
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
        .count();

    assert_eq!(
        session.layouts.len(),
        dir_count,
        "every layout file must load exactly once"
    );

    assert_eq!(session.language_data.language, "english");
    assert!(!session.language_data.bigrams.is_empty());

    // The loaded qwerty carries the expected keys — same parse path as
    // the characterization suite, wired through the session.
    let qwerty = session.layout("qwerty").expect("qwerty must exist");

    assert_eq!(qwerty.matrix[0], 'q');
    assert_eq!(qwerty.matrix[9], 'p');
    assert_eq!(qwerty.matrix[29], '/');

    assert!(session.layout("no_such_layout").is_none());
}

#[test]
fn language_name_is_matched_case_insensitively()
{
    let session = Session::load(&static_dir(), "English").expect("'English' must load");

    assert!(session.layout("qwerty").is_some());
}

#[test]
fn missing_directory_is_a_result_not_a_panic()
{
    let err = Session::load(Path::new("/nonexistent/data/dir"), "english").unwrap_err();

    assert!(
        matches!(err, SessionError::Io { ref path, .. } if path == Path::new("/nonexistent/data/dir/layouts/english")),
        "expected Io on the layouts dir, got {err:?}"
    );
}

#[test]
fn language_file_errors_are_results_naming_the_path()
{
    // A fixture directory with layouts but no (or broken) language
    // file: both failure modes must surface as results.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-fixture");

    std::fs::create_dir_all(dir.join("layouts/english")).unwrap();
    std::fs::write(dir.join("layouts/english/qwerty.txt"), "qwertyuiop").unwrap();

    // No language_data/english.json -> Io, naming the missing path.
    let err = Session::load(&dir, "english").unwrap_err();

    match err
    {
        | SessionError::Io { path, .. } =>
        {
            assert!(
                path.ends_with("language_data/english.json"),
                "expected the language path in the error, got {path:?}"
            );
        },
        | other => panic!("expected Io for the missing language file, got {other:?}"),
    }

    // Garbage JSON -> Json, naming the same path.
    std::fs::create_dir_all(dir.join("language_data")).unwrap();
    std::fs::write(dir.join("language_data/english.json"), "{ not json").unwrap();

    let err = Session::load(&dir, "english").unwrap_err();

    assert!(
        matches!(err, SessionError::Json { .. }),
        "expected Json for the unparseable language file, got {err:?}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn active_layout_round_trips_and_unknown_names_are_errors()
{
    let mut session = Session::load(&static_dir(), "english").unwrap();

    assert!(session.active().is_none());

    session.set_active("qwerty").unwrap();

    assert_eq!(session.active(), session.layout("qwerty"));

    // A failed set_active leaves the previous active layout in place.
    let err = session.set_active("no_such_layout").unwrap_err();

    assert!(
        matches!(err, SessionError::UnknownLayout(ref n) if n == "no_such_layout"),
        "got {err:?}"
    );

    assert_eq!(session.active(), session.layout("qwerty"));
}

#[test]
fn analysis_runs_on_an_in_memory_session_without_a_filesystem()
{
    // The second adapter: fixtures built in memory, no data directory
    // touched. A minimal corpus — one character, no grams — is enough
    // to prove the analysis seam runs.
    let mut characters = HashMap::new();
    characters.insert("q".to_string(), 1.0_f32);

    let language_data = LanguageData {
        language: "fixture".to_string(),
        characters,
        bigrams: HashMap::new(),
        skipgrams: HashMap::new(),
        skipgrams2: HashMap::new(),
        skipgrams3: HashMap::new(),
        trigrams: HashMap::new(),
    };

    let mut layouts = HashMap::new();
    layouts.insert("flat".to_string(), Layout::from(['q'; 30]));

    let mut session = Session::in_memory(language_data, layouts);

    session.set_active("flat").unwrap();

    let analysis = Analysis::new(session.active().unwrap(), &session.language_data, false);

    // The point is the seam: no panic, no filesystem, a metric comes
    // back (zero here — the fixture corpus has no grams).
    assert_eq!(analysis.rank_metric(), 0.0);
}

#[test]
fn session_load_matches_the_characterization_parse_path()
{
    // Session::load must produce exactly what DataFetch::parse_layout
    // produces for the same file — one parse path, two callers.
    let session = Session::load(&static_dir(), "english").unwrap();

    let raw = read_to_string(static_dir().join("layouts/english/aptv3.txt")).unwrap();
    let expected = kbmodel_core::data_dir::DataFetch::parse_layout(raw.as_str());

    assert_eq!(session.layout("aptv3"), Some(&expected));
}
