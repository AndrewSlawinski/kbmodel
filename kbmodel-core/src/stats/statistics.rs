use crate::stats::data_set::DataSet;
use crate::stats::stat_matrices::StatMatrices;
use crate::stats::stat_type::StatTypes;
use crate::stats::statistics::DataSet::{
    BIGRAM,
    CHARACTER,
    DISJOINT,
    S1,
    S2,
    S3,
    TRIGRAM,
};
use core::fmt::{
    Display,
    Formatter,
};
use indexmap::IndexMap;
use std::fmt;
use std::ops::Index;

pub struct Statistics
{
    map: IndexMap<DataSet, IndexMap<StatTypes, f32>>,
}

impl Default for Statistics
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl From<&[DataSet]> for Statistics
{
    fn from(data_sets: &[DataSet]) -> Self
    {
        let mut map = IndexMap::new();

        let bigram_types = StatTypes::bigrams();
        let columns = StatTypes::columns();

        for data_set in data_sets
        {
            let mut stat_types = IndexMap::new();

            if *data_set == CHARACTER
            {
                for column in columns.as_slice()
                {
                    stat_types.insert(*column, 0.0);
                }
            }
            else
            {
                for bigram_type in bigram_types.as_slice()
                {
                    stat_types.insert(*bigram_type, 0.0);
                }
            }

            map.insert(*data_set, stat_types);
        }

        Self { map }
    }
}

impl Statistics
{
    pub fn new() -> Self
    {
        let mut map = IndexMap::new();

        let columns = StatTypes::columns();
        let bigram_types = StatTypes::bigrams();
        let trigram_types = StatTypes::trigrams();

        for data_set in DataSet::all_datasets()
        {
            let mut stat_types = IndexMap::new();

            match data_set
            {
                | CHARACTER =>
                {
                    for column in columns.as_slice()
                    {
                        stat_types.insert(*column, 0.0);
                    }
                },
                | TRIGRAM =>
                {
                    for trigram_type in trigram_types.as_slice()
                    {
                        stat_types.insert(*trigram_type, 0.0);
                    }
                },
                | _ =>
                {
                    for bigram_type in bigram_types.as_slice()
                    {
                        stat_types.insert(*bigram_type, 0.0);
                    }
                },
            }

            map.insert(data_set, stat_types);
        }

        Self { map }
    }

    pub fn compute(
        &mut self,
        characters: &[char],
        matrices: &StatMatrices,
        allow_punctuation: &bool,
    )
    {
        for (key, value) in self.map.iter_mut()
        {
            match key
            {
                | CHARACTER =>
                {
                    key.get_map_fn(allow_punctuation)(characters, &matrices.char_map, value)
                },
                | BIGRAM =>
                {
                    key.get_map_fn(allow_punctuation)(characters, &matrices.bigram_map, value)
                },
                | S1 => key.get_map_fn(allow_punctuation)(characters, &matrices.skip1_map, value),
                // S2 and S3 score against skip2_map on purpose: skip2_map
                // exists to carry derived data the source corpus does not
                // contain, and S3 deliberately shares S2's matrix. This is
                // design, not a copy-paste bug — changing it is a deliberate
                // behavior change (see the characterization suite).
                | S2 => key.get_map_fn(allow_punctuation)(characters, &matrices.skip2_map, value),
                | S3 => key.get_map_fn(allow_punctuation)(characters, &matrices.skip2_map, value),
                | DISJOINT =>
                {
                    key.get_map_fn(allow_punctuation)(characters, &matrices.disjoint_map, value)
                },
                | TRIGRAM =>
                {
                    key.get_map_fn(allow_punctuation)(characters, &matrices.trigram_map, value)
                },
            }
        }
    }

    pub fn table_format(&self) -> String
    {
        let mut format: String = String::new();

        let headers = format!("\t{:17}Percent:\n", "",);

        format.push_str(&headers);

        self.map.iter().for_each(|(dataset_type, stat_maps)| {
            let dataset_name = format!("{dataset_type:?}");

            format.push_str(&format!("{}:\n", &dataset_name));

            for a in stat_maps.iter()
            {
                let stat_name = format!("{:?}", a.0);

                let value = format!("{:.3}%", a.1 * 100.);

                let s = format!("\t{:14}{:3}{value: >7}\n", &stat_name, "",);

                format.push_str(s.as_str());
            }

            format.push('\n');
        });

        format[0 .. (format.len() - 1)].to_string()
    }

    pub fn score(&self, data_sets: &[DataSet], stat_types: &[StatTypes]) -> f32
    {
        let mut score = 0.;

        for data_set in data_sets
        {
            let map = &self.map[data_set];

            for stat_type in stat_types
            {
                let weight = stat_type.get_weight();

                let value = map[stat_type] * weight;

                score += value;
            }
        }

        score *= 100.;

        score
    }
}

impl Index<&DataSet> for Statistics
{
    type Output = IndexMap<StatTypes, f32>;

    fn index(&self, index: &DataSet) -> &Self::Output
    {
        &self.map[index]
    }
}

impl Index<&(DataSet, StatTypes)> for Statistics
{
    type Output = f32;

    fn index(&self, index: &(DataSet, StatTypes)) -> &Self::Output
    {
        &self.map[&index.0][&index.1]
    }
}

impl Display for Statistics
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result
    {
        let mut format = String::new();

        for (data_set, stat_types) in self.map.iter()
        {
            format.push_str(&format!("{data_set:?}:\n"));

            for (stat_type, value) in stat_types.iter()
            {
                let _type = format!("{stat_type:?}");
                let _value = format!("{:.4}%", value * 100.0);

                let string = format!("{_type:12}{:5}{_value:>8}\n", "");

                format.push_str(string.as_str());
            }

            format.push('\n');
        }

        write!(f, "{format}")
    }
}
