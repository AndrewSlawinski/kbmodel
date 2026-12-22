use crate::language_data::LanguageData;
use crate::layout::layout::Layout;
use crate::layout::position::Position;
use std::collections::HashMap;

pub struct StatMatrices
{
    pub char_map: [f32; 30],

    pub bigram_map: [f32; 900],
    pub disjoint_map: [f32; 900],

    pub skip1_map: [f32; 900],
    pub skip2_map: [f32; 900],
    pub skip3_map: [f32; 900],

    pub trigram_map: [f32; 27000],
}

#[allow(dead_code)]
impl Default for StatMatrices
{
    fn default() -> Self
    {
        Self {
            char_map: [0.; 30],
            bigram_map: [0.; 900],
            disjoint_map: [0.; 900],
            skip1_map: [0.; 900],
            skip2_map: [0.; 900],
            skip3_map: [0.; 900],
            trigram_map: [0.; 27000],
        }
    }
}

impl StatMatrices
{
    pub fn compute(&mut self, layout: &Layout, language_data: &LanguageData)
    {
        // The seven builders write disjoint fields, so rayon runs them
        // concurrently — parallelism inside the implementation, where
        // it belongs, not in the adapters calling it.
        rayon::scope(|s| {
            s.spawn(|_| Self::char_map(&mut self.char_map, layout, &language_data.characters));
            s.spawn(|_| Self::bigram_map(&mut self.bigram_map, layout, &language_data.bigrams));
            s.spawn(|_| {
                Self::disjoint_map(&mut self.disjoint_map, layout, &language_data.trigrams)
            });
            s.spawn(|_| Self::bigram_map(&mut self.skip1_map, layout, &language_data.skipgrams));
            s.spawn(|_| Self::bigram_map(&mut self.skip2_map, layout, &language_data.skipgrams2));
            s.spawn(|_| Self::bigram_map(&mut self.skip3_map, layout, &language_data.skipgrams3));
            s.spawn(|_| Self::trigram_map(&mut self.trigram_map, layout, &language_data.trigrams));
        });
    }

    fn char_map(a: &mut [f32; 30], layout: &Layout, hash_map: &HashMap<String, f32>)
    {
        for (i, char) in layout.matrix.iter().enumerate()
        {
            let format = format!("{char}");

            a[i] = *hash_map.get(&format).unwrap_or(&0.0);
        }
    }

    fn bigram_map(a: &mut [f32; 900], layout: &Layout, hash_map: &HashMap<String, f32>)
    {
        for (i, c0) in layout.matrix.iter().enumerate()
        {
            for (j, c1) in layout.matrix.iter().enumerate()
            {
                let index = j + (i * 30);
                let format = format!("{c0}{c1}");

                a[index] = *hash_map.get(&format).unwrap_or(&0.0);
            }
        }
    }

    /// Disjoint trigram frequencies, derived on purpose: the corpus has
    /// no dedicated disjoint field because which trigrams are disjoint —
    /// the middle key crossing the grid's left/right half boundary — is
    /// layout-dependent geometry, not corpus data. This folds them from
    /// the trigram data at analysis time. Confirmed intentional by the
    /// project owner — not a stopgap to replace.
    fn disjoint_map(a: &mut [f32; 900], layout: &Layout, hash_map: &HashMap<String, f32>)
    {
        for (i, c0) in layout.matrix.iter().enumerate()
        {
            let i_left = Position::new(i as u8).column() < 5;

            for (j, c1) in layout.matrix.iter().enumerate()
            {
                let j_left = Position::new(j as u8).column() < 5;

                if i_left == j_left
                {
                    continue;
                }

                for (k, c2) in layout.matrix.iter().enumerate()
                {
                    if i_left != (Position::new(k as u8).column() < 5)
                    {
                        continue;
                    }

                    let index = k + (i * 30);
                    let format = format!("{c0}{c1}{c2}");

                    a[index] += *hash_map.get(&format).unwrap_or(&0.0);
                }
            }
        }
    }

    fn trigram_map(a: &mut [f32; 27000], layout: &Layout, hash_map: &HashMap<String, f32>)
    {
        for (i, c0) in layout.matrix.iter().enumerate()
        {
            for (j, c1) in layout.matrix.iter().enumerate()
            {
                for (k, c2) in layout.matrix.iter().enumerate()
                {
                    let index = k + (j * 30) + (i * 900);
                    let format = format!("{c0}{c1}{c2}");
                    let value = *hash_map.get(&format).unwrap_or(&0.0);

                    a[index] = value;
                }
            }
        }
    }
}
