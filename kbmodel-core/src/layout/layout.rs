use crate::hand::finger::Finger;
use core::fmt::{
    Display,
    Formatter,
};
use std::collections::HashMap;
use std::ops::Index;

pub type CharToFinger = HashMap<u8, usize>;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout
{
    pub matrix: [char; 30],
}

impl Layout
{
    pub fn get_character_indexed() -> char
    {
        return ' ';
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

impl Index<Finger> for Layout
{
    type Output = &'a[char];

    #[inline]
    fn index<'a>(&'a self, index: Finger<>) -> &'a Self::Output
    {
        &self
            .matrix
            .iter()
            .enumerate()
            .filter(|(i, _)| -> bool { i % 10 == (index as usize) })
            .collect()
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
