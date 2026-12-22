use crate::hand::finger::Finger;
use crate::layout::position::Position;
use core::fmt::{
    Display,
    Formatter,
};
use std::ops::Index;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout
{
    pub matrix: [char; 30],
}

impl Layout
{
    /// The character at `position`.
    pub fn char_at(&self, position: Position) -> char
    {
        self.matrix[position.index() as usize]
    }

    /// The position of `c` — the layout's inverse mapping, the lookup a
    /// remap needs: "which key produces this character?"
    ///
    /// `None` when the layout has no such key. A character sitting at
    /// more than one position (seven english layouts repeat one; a short
    /// layout pads with spaces) resolves to its first position in
    /// row-major order.
    pub fn position_of(&self, c: char) -> Option<Position>
    {
        self.matrix
            .iter()
            .position(|&matrix_c| matrix_c == c)
            .map(|index| Position::new(index as u8))
    }

    /// The finger that covers `position`: columns 0-9 map to left-pinky
    /// through right-pinky.
    pub fn finger_at(&self, position: Position) -> Finger
    {
        Finger::from(position.column())
    }
}

impl Index<usize> for Layout
{
    type Output = char;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output
    {
        &self.matrix[index]
    }
}

impl From<[char; 30]> for Layout
{
    fn from(layout: [char; 30]) -> Self
    {
        // const FINGER_TO_COLUMN: Fixed<usize> = [
        //     0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 0, 1, 2, 3, 3, 4, 4, 5, 6,
        //     7,
        // ];

        Self { matrix: layout }
    }
}

impl Display for Layout
{
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    {
        let mut result = vec![];

        for i in 0 .. self.matrix.len()
        {
            let c = self.matrix[i].to_string();

            result.push(c);

            if (i + 1) % 10 == 0
            {
                result.push("\n".parse().unwrap());
            }
            else
            {
                result.push(" ".parse().unwrap());
            }
        }

        return write!(f, "{}", result.join(""));
    }
}
