use crate::stats::predicates::Predicates;
use crate::stats::stat_type::StatTypes::*;

#[allow(non_camel_case_types)]
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum StatTypes
{
    SF,
    SF_JUMP,
    SF_SLIDE,
    LS,
    IN,
    OUT,
    UP,
    DOWN,
    ALTERNATE,
    REPEAT,
    ROW_SKIP,
    SCISSOR,
    REDIRECT,
    INDEX,
    MIDDLE,
    RING,
    LITTLE,
    TOP_ROW,
    HOME_ROW,
    BOTTOM_ROW,
}

impl StatTypes
{
    pub const fn test_get_predicates(&self) -> Vec<fn(array: &[u8]) -> bool>
    {
        match self
        {
            | SF =>
            {
                vec![]
            },

            | SF_JUMP =>
            {
                vec![]
            },

            | SF_SLIDE =>
            {
                vec![]
            },

            | LS =>
            {
                vec![]
            },

            | IN =>
            {
                vec![]
            },

            | OUT =>
            {
                vec![]
            },

            | UP =>
            {
                vec![]
            },

            | DOWN =>
            {
                vec![]
            },

            | ALTERNATE =>
            {
                vec![]
            },

            | REPEAT =>
            {
                vec![]
            },

            | ROW_SKIP =>
            {
                vec![]
            },

            | SCISSOR =>
            {
                vec![]
            },

            | REDIRECT =>
            {
                vec![]
            },

            | INDEX =>
            {
                vec![]
            },

            | MIDDLE =>
            {
                vec![]
            },

            | RING =>
            {
                vec![]
            },

            | LITTLE =>
            {
                vec![]
            },

            | TOP_ROW =>
            {
                vec![]
            },

            | HOME_ROW =>
            {
                vec![]
            },

            | BOTTOM_ROW =>
            {
                vec![]
            },
        }
    }

    #[inline]
    pub const fn get_predicate_fn(&self) -> fn(array: &[u8]) -> bool
    {
        match self
        {
            | SF => Predicates::is_same_finger_gram,
            | SF_JUMP => Predicates::is_bad_same_finger_gram,
            | SF_SLIDE => Predicates::is_slide,
            | LS => Predicates::is_lateral_stretch,
            | ALTERNATE => Predicates::is_alternate,
            | REDIRECT => Predicates::is_redirect,
            | REPEAT => Predicates::is_repeat,
            | SCISSOR => Predicates::is_scissor,
            | ROW_SKIP => Predicates::is_row_skip,
            | IN => Predicates::is_inroll,
            | OUT => Predicates::is_outroll,
            | UP => Predicates::is_uproll,
            | DOWN => Predicates::is_downroll,

            | LITTLE => |array| array[0] % 10 == 9 || array[0] % 10 == 0,
            | RING => |array| array[0] % 10 == 8 || array[0] % 10 == 1,
            | MIDDLE => |array| array[0] % 10 == 7 || array[0] % 10 == 2,
            | INDEX =>
            {
                |array| {
                    match array[0] % 10
                    {
                        | 3 ..= 6 => true,
                        | _ => false,
                    }
                }
            },
            | TOP_ROW => |array| array[0] / 10 == 0,
            | HOME_ROW => |array| array[0] / 10 == 1,
            | BOTTOM_ROW => |array| array[0] / 10 == 2,
        }
    }

    pub fn get_weight(&self) -> f32
    {
        match self
        {
            | SF_JUMP => 3.0,
            | SF_SLIDE => 0.9,
            | LS => 2.2,
            | ROW_SKIP => 2.4,
            | SCISSOR => 2.6,
            | REPEAT => 1.0,
            | SF => 2.2,

            | IN => 1.0,
            | OUT => 0.8,
            | UP => 1.0,
            | DOWN => 1.3,

            | ALTERNATE => 0.9,
            | REDIRECT => 1.4,

            // Fingers
            | INDEX => 0.8,
            | MIDDLE => 1.0,
            | RING => 1.3,
            | LITTLE => 1.6,

            // Rows
            | TOP_ROW => 1.0,
            | HOME_ROW => 0.5,
            | BOTTOM_ROW => 1.0,
        }
    }

    pub fn bigrams() -> Vec<StatTypes>
    {
        vec![
            SF, SF_JUMP, SF_SLIDE, LS, ALTERNATE, REPEAT, SCISSOR, ROW_SKIP, IN, OUT, UP, DOWN,
        ]
    }

    pub fn trigrams() -> Vec<StatTypes>
    {
        vec![
            SF, SF_JUMP, SF_SLIDE, LS, ALTERNATE, REDIRECT, REPEAT, SCISSOR, ROW_SKIP, IN, OUT, UP,
            DOWN,
        ]
    }

    pub fn columns() -> Vec<StatTypes>
    {
        vec![INDEX, MIDDLE, RING, LITTLE, TOP_ROW, HOME_ROW, BOTTOM_ROW]
    }
}
