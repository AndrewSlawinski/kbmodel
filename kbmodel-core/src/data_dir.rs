use crate::layout::layout::Layout;

/// The layout-file parser.
///
/// IO used to live here too (`DataFetch` walked `static/` relative to
/// the working directory and panicked on any failure); that moved to
/// [`crate::session::Session::load`], which resolves a data directory
/// and reports failures as results. What remains is the pure parsing
/// the characterization tests pin.
pub struct DataFetch {}

impl DataFetch
{
    pub fn parse_layout(string: &str) -> Layout
    {
        let mut layout = [' '; 30];

        string
            .to_string()
            .chars()
            .filter(|x| !x.is_whitespace())
            .enumerate()
            .for_each(|(i, c)| layout[i] = c);

        Layout::from(layout)
    }
}
