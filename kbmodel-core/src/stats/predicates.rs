use crate::layout::position::Position;

pub struct Predicates;

impl Predicates
{
    #[inline]
    pub const fn min<'a>(i: &'a u8, j: &'a u8) -> &'a u8
    {
        if *i <= *j { i } else { j }
    }

    #[inline]
    pub const fn max<'a>(i: &'a u8, j: &'a u8) -> &'a u8
    {
        if *i >= *j { i } else { j }
    }

    #[inline]
    pub const fn all_equal(ngram: &[u8]) -> bool
    {
        if ngram.len() == 1
        {
            return true;
        }

        let mut i = 1;
        while i < ngram.len()
        {
            if ngram[i - 1] != ngram[i]
            {
                return false;
            }

            i += 1;
        }

        true
    }

    #[allow(unused)]
    #[inline]
    const fn unique(ngram: &[u8]) -> bool
    {
        let mut x = 0;

        while x < ngram.len()
        {
            let mut j = 0;
            let mut y = 0;

            while y < ngram.len()
            {
                j += if ngram[x] == ngram[y] { 1 } else { 0 };
                y += 1;
            }

            if j > 1
            {
                return false;
            }

            x += 1;
        }

        true
    }

    #[inline]
    pub const fn all_same_column(ngram: &[u8]) -> bool
    {
        let mut i = 1;

        while i < ngram.len()
        {
            if Position::new(ngram[0]).column() != Position::new(ngram[i]).column()
            {
                return false;
            }

            i += 1;
        }

        true
    }

    #[inline]
    pub const fn is_row_skip(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                let m_row = Position::new(ngram[0]).row();
                let n_row = Position::new(ngram[1]).row();

                let same_hand = (m_column < 5) == (n_column < 5);

                let row_diff = m_row.abs_diff(n_row);

                row_diff > 1 && same_hand
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut skip = true;

                while i < ngram.len() && skip
                {
                    skip = Self::is_row_skip(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                skip
            },
        }
    }

    #[inline]
    pub const fn is_uproll(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                let m_row = Position::new(ngram[0]).row();
                let n_row = Position::new(ngram[1]).row();

                let same_hand = (m_column < 5) == (n_column < 5);

                !Self::is_same_finger_gram(ngram) && m_row < n_row && same_hand
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut upward = true;

                while i < ngram.len() && upward
                {
                    upward = Self::is_uproll(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                upward
            },
        }
    }

    #[inline]
    pub const fn is_downroll(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                let m_row = Position::new(ngram[0]).row();
                let n_row = Position::new(ngram[1]).row();

                let same_hand = (m_column < 5) == (n_column < 5);

                !Self::is_same_finger_gram(ngram) && m_row > n_row && same_hand
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut downward = true;

                while i < ngram.len() && downward
                {
                    downward = Self::is_downroll(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                downward
            },
        }
    }

    #[inline]
    pub const fn is_leftroll(ngram: &[u8]) -> bool
    {
        let mut i = 1;
        while i < ngram.len()
        {
            let n_column = Position::new(ngram[i]).column();
            let m_column = Position::new(ngram[i - 1]).column();

            if m_column <= n_column
            {
                return false;
            }

            i += 1;
        }

        true
    }

    #[inline]
    pub const fn is_rightroll(ngram: &[u8]) -> bool
    {
        let mut i = 1;
        while i < ngram.len()
        {
            let n_column = Position::new(ngram[i]).column();
            let m_column = Position::new(ngram[i - 1]).column();

            if m_column >= n_column
            {
                return false;
            }

            i += 1;
        }

        true
    }

    #[inline]
    pub const fn is_redirect(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 | 2 => false,
            | 3 .. =>
            {
                let mut i = 1;
                let mut redirect_alignment: i32 = 0;

                while i < ngram.len()
                {
                    let n_column = Position::new(ngram[i]).column();
                    let m_column = Position::new(ngram[i - 1]).column();

                    let same_hand = (m_column < 5) == (n_column < 5);

                    if !Self::is_same_finger_gram(&[ngram[i - 1], ngram[i]]) && same_hand
                    {
                        redirect_alignment += if m_column < n_column { -1 } else { 1 }
                    }

                    i += 1;
                }

                (redirect_alignment.strict_abs() as usize + 1) < ngram.len()
            },
        }
    }

    #[inline]
    pub const fn is_repeat(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 => ngram[0] == ngram[1],
            | 3 .. =>
            {
                let mut i = 1;

                while i < ngram.len()
                {
                    if ngram[i - 1] != ngram[i]
                    {
                        return false;
                    }

                    i += 1;
                }

                true
            },
        }
    }

    #[inline]
    pub const fn is_same_finger_gram(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                ngram[0] != ngram[1]
                    && match m_column
                    {
                        | 3 | 4 => n_column == 3 || n_column == 4,
                        | 5 | 6 => n_column == 5 || n_column == 6,
                        | _ => m_column == n_column,
                    }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut sf = true;

                while i < ngram.len() && sf
                {
                    sf = Self::is_same_finger_gram(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                sf
            },
        }
    }

    #[inline]
    pub const fn is_bad_same_finger_gram(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                Self::is_row_skip(&[ngram[0], ngram[1]])
                    && ngram[0] != ngram[1]
                    && match m_column
                    {
                        | 3 | 4 => n_column == 3 || n_column == 4,
                        | 5 | 6 => n_column == 5 || n_column == 6,
                        | _ => m_column == n_column,
                    }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut sf = true;

                while i < ngram.len() && sf
                {
                    sf = Self::is_bad_same_finger_gram(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                sf
            },
        }
    }

    #[inline]
    pub const fn is_slide(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                (1 + Position::new(ngram[0]).row() == Position::new(ngram[1]).row())
                    && (Position::new(ngram[0]).column() == Position::new(ngram[1]).column())
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut slide = true;

                while i < ngram.len() && slide
                {
                    slide = Self::is_slide(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                slide
            },
        }
    }

    #[inline]
    pub const fn is_scissor(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                let m_row = Position::new(ngram[0]).row();
                let n_row = Position::new(ngram[1]).row();

                let same_hand = (m_column < 5) == (n_column < 5);

                let same_column = m_column == n_column
                    || match m_column
                    {
                        | 3 | 4 => n_column == 3 || n_column == 4,
                        | 5 | 6 => n_column == 5 || n_column == 6,
                        | _ => false,
                    };

                let column_diff = m_column.abs_diff(n_column);
                let row_diff = m_row.abs_diff(n_row);

                same_hand
                    && !same_column
                    && match ngram[0]
                    {
                        // Little
                        | 0 | 9 =>
                        {
                            let type_a = row_diff > 1 && (column_diff == 1 || column_diff == 2);
                            let type_b = row_diff == 1 && column_diff == 1;

                            type_a || type_b
                        },
                        | 20 | 29 =>
                        {
                            row_diff > 1
                                && (column_diff == 1 || column_diff == 3 || column_diff == 4)
                        },

                        // Ring
                        | 1 | 8 => row_diff > 1 && column_diff == 1,
                        | 21 | 28 =>
                        {
                            row_diff > 1 && column_diff >= 1 && (ngram[1] != 2 && ngram[1] != 7)
                        },

                        // Middle
                        | 2 | 7 => ngram[1] == 24 || ngram[1] == 25,
                        | 22 | 27 => row_diff > 1 && column_diff >= 1,

                        // Index
                        | 3 | 6 => row_diff > 1 && column_diff >= 1,
                        | 23 | 26 => false,
                        | 4 | 5 => row_diff > 1 && column_diff > 1,
                        | 24 | 25 => ngram[1] == 2 || ngram[1] == 7,

                        | _ => false,
                    }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut scissor = true;

                while i < ngram.len() && scissor
                {
                    scissor = Self::is_scissor(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                scissor
            },
        }
    }

    #[inline]
    pub const fn is_lateral_stretch(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                let min = Self::min(&m_column, &n_column);
                let max = Self::max(&m_column, &n_column);

                match (min, max)
                {
                    | (0 ..= 2, 4) => true,
                    | (5, 7 ..= 9) => true,
                    | _ => false,
                }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut ls = true;

                while i < ngram.len() && ls
                {
                    ls = Self::is_lateral_stretch(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                ls
            },
        }
    }

    #[inline]
    pub const fn is_inroll(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                match m_column
                {
                    | 0 ..= 2 => m_column < n_column && n_column <= 4,
                    // Left inner
                    | 3 ..= 4 => false,
                    // Right inner
                    | 5 ..= 6 => false,
                    | 7 ..= 9 => m_column > n_column && n_column >= 5,
                    | _ => panic!(),
                }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut ir = true;

                while i < ngram.len() && ir
                {
                    ir = Self::is_inroll(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                ir
            },
        }
    }

    #[inline]
    pub const fn is_outroll(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                let m_column = Position::new(ngram[0]).column();
                let n_column = Position::new(ngram[1]).column();

                match n_column
                {
                    | 0 ..= 2 => n_column < m_column && m_column <= 4,
                    // Left inner
                    | 3 ..= 4 => false,
                    // Right inner
                    | 5 ..= 6 => false,
                    | 7 ..= 9 => n_column > m_column && m_column >= 5,
                    | _ => panic!(),
                }
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut or = true;

                while i < ngram.len() && or
                {
                    or = Self::is_outroll(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                or
            },
        }
    }

    #[inline]
    pub const fn is_alternate(ngram: &[u8]) -> bool
    {
        match ngram.len()
        {
            | 0 => panic!(),
            | 1 => false,
            | 2 =>
            {
                (Position::new(ngram[0]).column() <= 5) != (Position::new(ngram[1]).column() <= 5)
            },
            | 3 .. =>
            {
                let mut i = 1;
                let mut alternate = true;

                while i < ngram.len() && alternate
                {
                    alternate = Self::is_alternate(&[ngram[i - 1], ngram[i]]);

                    i += 1;
                }

                alternate
            },
        }
    }
}
