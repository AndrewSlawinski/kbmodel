//! Tests for candidate 4: the Position type, the layout's inverse
//! mapping, and the remap seam an OS adapter will sit behind.

use kbmodel_core::hand::finger::Finger;
use kbmodel_core::layout::layout::Layout;
use kbmodel_core::layout::position::Position;
use kbmodel_core::remap::{
    RemapBackend,
    RemapError,
};
use kbmodel_core::session::Session;
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

fn static_dir() -> PathBuf
{
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../static")
}

#[test]
fn position_geometry_round_trips()
{
    assert_eq!(
        (Position::ROWS, Position::COLUMNS, Position::COUNT),
        (3, 10, 30)
    );

    for index in 0 .. 30_u8
    {
        let position = Position::new(index);

        assert_eq!(position.index(), index);
        assert_eq!(position.row(), index / 10);
        assert_eq!(position.column(), index % 10);

        // Row-major reconstruction lands back on the same position.
        assert_eq!(
            Position::new(position.row() * 10 + position.column()),
            position
        );
    }
}

#[test]
fn layout_inverse_mapping_round_trips_on_every_english_layout()
{
    let session = Session::load(&static_dir(), "english").unwrap();

    assert!(session.layouts.len() > 100, "the english layout corpus");

    for (name, layout) in &session.layouts
    {
        for index in 0 .. 30_u8
        {
            let position = Position::new(index);
            let c = layout.char_at(position);

            // Every key the layout has is findable, and the first-match
            // round-trip lands on a position holding that character.
            // Exact-position equality does not hold for every layout:
            // seven english layouts repeat a character and a short one
            // pads with spaces — the character does round-trip.
            let found = layout
                .position_of(c)
                .unwrap_or_else(|| panic!("{name}: char_at({index}) is not findable"));

            assert_eq!(layout.char_at(found), c, "{name}: round-trip at {index}");

            // The finger at a position is the column's finger.
            assert_eq!(
                layout.finger_at(position),
                Finger::from(position.column()),
                "{name}: finger_at disagrees with the column map at {index}"
            );
        }
    }
}

#[test]
fn position_of_is_none_for_a_character_the_layout_lacks()
{
    let layout = Layout::from([
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '1', '2', '3', '4',
    ]);

    assert_eq!(layout.position_of('a'), Some(Position::new(0)));
    assert_eq!(layout.position_of('z'), Some(Position::new(25)));
    assert_eq!(layout.position_of('~'), None);
}

#[test]
fn position_of_prefers_the_first_position_for_duplicates()
{
    let mut matrix = [' '; 30];
    matrix[3] = 'q';
    matrix[17] = 'q';

    let layout = Layout::from(matrix);

    assert_eq!(
        layout.position_of('q'),
        Some(Position::new(3)),
        "row-major first match wins"
    );
}

#[derive(Default)]
struct CountingBackend
{
    applies: Rc<Cell<usize>>,
    restores: Rc<Cell<usize>>,
}

impl RemapBackend for CountingBackend
{
    fn apply(&mut self, _layout: &Layout) -> Result<(), RemapError>
    {
        self.applies.set(self.applies.get() + 1);

        Ok(())
    }

    fn restore(&mut self) -> Result<(), RemapError>
    {
        self.restores.set(self.restores.get() + 1);

        Ok(())
    }
}

#[derive(Default)]
struct RecordingBackend
{
    applied: Option<[char; 30]>,
    restores: usize,
}

impl RemapBackend for RecordingBackend
{
    fn apply(&mut self, layout: &Layout) -> Result<(), RemapError>
    {
        self.applied = Some(layout.matrix);

        Ok(())
    }

    fn restore(&mut self) -> Result<(), RemapError>
    {
        self.applied = None;
        self.restores += 1;

        Ok(())
    }
}

struct FailingBackend;

impl RemapBackend for FailingBackend
{
    fn apply(&mut self, _layout: &Layout) -> Result<(), RemapError>
    {
        Err(RemapError("device unavailable".to_string()))
    }

    fn restore(&mut self) -> Result<(), RemapError>
    {
        Err(RemapError("device unavailable".to_string()))
    }
}

#[test]
fn the_remap_seam_is_object_safe_and_drives_a_lifecycle()
{
    let session = Session::load(&static_dir(), "english").unwrap();
    let qwerty = session.layout("qwerty").expect("qwerty is loaded");
    let aptv3 = session.layout("aptv3").expect("aptv3 is loaded");

    // A front-end holds Box<dyn RemapBackend>: apply the layout the
    // user picks, apply again on switch, restore on exit.
    let backend = CountingBackend::default();
    let applies = backend.applies.clone();
    let restores = backend.restores.clone();
    let mut backend: Box<dyn RemapBackend> = Box::new(backend);

    backend.apply(qwerty).unwrap();
    backend.apply(aptv3).unwrap();
    backend.restore().unwrap();

    assert_eq!(applies.get(), 2);
    assert_eq!(restores.get(), 1);
}

#[test]
fn apply_carries_the_layout_through_to_the_backend()
{
    let session = Session::load(&static_dir(), "english").unwrap();
    let qwerty = session.layout("qwerty").expect("qwerty is loaded");

    let mut backend = RecordingBackend::default();

    backend.apply(qwerty).unwrap();
    assert_eq!(backend.applied, Some(qwerty.matrix));

    backend.restore().unwrap();
    assert_eq!(backend.applied, None);
    assert_eq!(backend.restores, 1);
}

#[test]
fn backend_failures_surface_as_remap_errors()
{
    let session = Session::load(&static_dir(), "english").unwrap();
    let qwerty = session.layout("qwerty").expect("qwerty is loaded");

    let mut backend = FailingBackend;

    let err = backend.apply(qwerty).unwrap_err();

    assert_eq!(err, RemapError("device unavailable".to_string()));
    assert_eq!(err.to_string(), "remap failed: device unavailable");
}
