use Hand::*;

use crate::hand::finger::Finger;

#[repr(u8)]
#[derive(Eq, Copy, Clone, Debug, PartialEq)]
pub enum Hand
{
    Left,
    Right,
}

impl std::ops::Not for Hand
{
    type Output = Self;

    fn not(self) -> Self::Output
    {
        match self
        {
            | Left => Right,
            | Right => Left,
        }
    }
}

impl From<Finger> for Hand
{
    fn from(value: Finger) -> Self
    {
        value.hand()
    }
}
