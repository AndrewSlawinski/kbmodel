//! Key positions on the analysis grid.
//!
//! A layout is a 3×10 grid of keys, and the statistics speak constantly
//! in rows and columns. The geometry lives here — the one place that
//! knows a position is a row-major index and what its row and column
//! are — so callers stop dividing and taking remainders by 10, and the
//! layout's inverse mapping and the remap seam have a named type to
//! speak in.

/// A key position on the 3×10 grid, stored as a row-major index
/// (`index = row * 10 + column`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position
{
    index: u8,
}

impl Position
{
    /// Columns on the grid.
    pub const COLUMNS: u8 = 10;
    /// Positions on the grid.
    pub const COUNT: u8 = Self::ROWS * Self::COLUMNS;
    /// Rows on the grid.
    pub const ROWS: u8 = 3;

    /// The position at row-major `index`.
    ///
    /// `index` is expected to be a grid position (`< COUNT`); every
    /// builder that produces positions — matrix enumeration, the
    /// layout's inverse map — only ever yields those.
    pub const fn new(index: u8) -> Self
    {
        Self { index }
    }

    /// The row-major index (`row * 10 + column`).
    pub const fn index(self) -> u8
    {
        self.index
    }

    /// The row: 0 (top) through `ROWS - 1` (bottom).
    pub const fn row(self) -> u8
    {
        self.index / Self::COLUMNS
    }

    /// The column: 0 (left) through `COLUMNS - 1` (right).
    pub const fn column(self) -> u8
    {
        self.index % Self::COLUMNS
    }
}
