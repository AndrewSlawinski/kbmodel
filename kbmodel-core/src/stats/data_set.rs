use crate::stats::data_set::DataSet::{
    BIGRAM,
    CHARACTER,
    DISJOINT,
    S1,
    S2,
    S3,
    TRIGRAM,
};
use crate::stats::stat_type::StatTypes;
use indexmap::IndexMap;

#[allow(non_camel_case_types)]
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum DataSet
{
    CHARACTER,
    BIGRAM,
    S1,
    S2,
    S3,
    DISJOINT,
    TRIGRAM,
}

impl DataSet
{
    pub const fn all_datasets() -> [DataSet; 7]
    {
        [CHARACTER, BIGRAM, DISJOINT, S1, S2, S3, TRIGRAM]
    }

    pub const fn get_map_fn(
        &self,
        allow_punctuation: &bool,
    ) -> fn(characters: &[char], data: &[f32], indexmap: &mut IndexMap<StatTypes, f32>)
    {
        match allow_punctuation
        {
            | true =>
            {
                match self
                {
                    | CHARACTER => Self::character,
                    | BIGRAM | DISJOINT | S1 | S2 | S3 => Self::bigram,
                    | TRIGRAM => Self::trigram,
                }
            },
            | false =>
            {
                match self
                {
                    | CHARACTER => Self::character_no_punctuation,
                    | BIGRAM | DISJOINT | S1 | S2 | S3 => Self::bigram_no_punctuation,
                    | TRIGRAM => Self::trigram_no_punctuation,
                }
            },
        }
    }

    // NOTE: Why does this loop structure exist?
    // In for some predicates it is simple enough to only loop over their set of values,
    // however it would be cumbersome to write a loop for predicates that don't have contiguous
    // or easily defined mappings.
    // This will require a complete rewrite if bi-lateral predicates are needed.

    fn character(characters: &[char], data: &[f32], index_map: &mut IndexMap<StatTypes, f32>)
    {
        for i in 0 .. characters.len()
        {
            for (key, value) in index_map.iter_mut()
            {
                let predicate = key.get_predicate_fn();

                if predicate(&[i as u8])
                {
                    *value = data[i];
                }
            }
        }
    }

    fn character_no_punctuation(
        characters: &[char],
        data: &[f32],
        index_map: &mut IndexMap<StatTypes, f32>,
    )
    {
        for (i, char) in characters.iter().enumerate()
        {
            if char.is_ascii_punctuation()
            {
                continue;
            }

            for (key, value) in index_map.iter_mut()
            {
                let predicate = key.get_predicate_fn();

                if predicate(&[i as u8])
                {
                    *value = data[i];
                }
            }
        }
    }

    fn bigram(characters: &[char], data: &[f32], index_map: &mut IndexMap<StatTypes, f32>)
    {
        for i in 0 .. characters.len()
        {
            for j in 0 .. characters.len()
            {
                for (key, value) in index_map.iter_mut()
                {
                    let predicate = key.get_predicate_fn();

                    if predicate(&[i as u8, j as u8])
                    {
                        let index = (i * 30) + j;
                        let val = data[index];

                        *value += val;
                    }
                }
            }
        }
    }

    fn bigram_no_punctuation(
        characters: &[char],
        data: &[f32],
        index_map: &mut IndexMap<StatTypes, f32>,
    )
    {
        for (i, c0) in characters.iter().enumerate()
        {
            if c0.is_ascii_punctuation()
            {
                continue;
            }

            for (j, c1) in characters.iter().enumerate()
            {
                if c1.is_ascii_punctuation()
                {
                    continue;
                }

                for (key, value) in index_map.iter_mut()
                {
                    let predicate = key.get_predicate_fn();

                    if predicate(&[i as u8, j as u8])
                    {
                        let index = (i * 30) + j;
                        let val = data[index];

                        *value += val;
                    }
                }
            }
        }
    }

    fn trigram(characters: &[char], data: &[f32], index_map: &mut IndexMap<StatTypes, f32>)
    {
        for i in 0 .. characters.len()
        {
            for j in 0 .. characters.len()
            {
                for k in 0 .. characters.len()
                {
                    for (key, value) in index_map.iter_mut()
                    {
                        let predicate = key.get_predicate_fn();

                        if predicate(&[i as u8, j as u8, k as u8])
                        {
                            let index = (i * 900) + (j * 30) + k;
                            let val = data[index];

                            *value += val;
                        }
                    }
                }
            }
        }
    }

    fn trigram_no_punctuation(
        characters: &[char],
        data: &[f32],
        index_map: &mut IndexMap<StatTypes, f32>,
    )
    {
        for (i, c0) in characters.iter().enumerate()
        {
            if c0.is_ascii_punctuation()
            {
                continue;
            }

            for (j, c1) in characters.iter().enumerate()
            {
                if c1.is_ascii_punctuation()
                {
                    continue;
                }

                for (k, c2) in characters.iter().enumerate()
                {
                    if c2.is_ascii_punctuation()
                    {
                        continue;
                    }

                    for (key, value) in index_map.iter_mut()
                    {
                        let predicate = key.get_predicate_fn();

                        if predicate(&[i as u8, j as u8, k as u8])
                        {
                            let index = (i * 900) + (j * 30) + k;
                            let val = data[index];

                            *value += val;
                        }
                    }
                }
            }
        }
    }
}
