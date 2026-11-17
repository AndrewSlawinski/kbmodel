use crate::stats::stat_type::StatTypes;

#[derive(Debug, Clone)]
pub struct WeightsMatrices
{
    pub character_weights: [f32; 30],
    pub character_types: [Vec<StatTypes>; 30],
    pub bigram_weights: [[f32; 30]; 30],
    pub bigram_types: [[Vec<StatTypes>; 30]; 30],
    pub trigram_weights: [[[f32; 30]; 30]; 30],
    pub trigram_types: [[[Vec<StatTypes>; 30]; 30]; 30],
}

impl WeightsMatrices
{
    pub fn default() -> WeightsMatrices
    {
        return Self {
            character_weights: [1.0f32; 30],
            character_types: Default::default(),
            bigram_weights: [[1.0f32; 30]; 30],
            bigram_types: Default::default(),
            trigram_weights: [[[1.0f32; 30]; 30]; 30],
            trigram_types: Default::default(),
        };
    }

    pub fn new() -> WeightsMatrices
    {
        let mut d = Self::default();

        Self::set_character_weights_matrix(&mut d.character_weights, &mut d.character_types);
        Self::set_bigram_weights_matrix(&mut d.bigram_weights, &mut d.bigram_types);
        Self::set_trigram_weights_matrix(&mut d.trigram_weights, &mut d.trigram_types);

        return d;
    }

    fn set_character_weights_matrix(
        character_weights_matrix: &mut [f32; 30],
        character_weights_type_matrix: &mut [Vec<StatTypes>; 30],
    )
    {
        let character_stat_type = StatTypes::columns();

        for i in 0 .. 30
        {
            for stat_type in character_stat_type.as_slice()
            {
                let predicate = stat_type.get_predicate_fn();
                let weight = stat_type.get_weight();

                if predicate(&[i as u8])
                {
                    character_weights_matrix[i] *= weight;
                    character_weights_type_matrix[i].push(*stat_type);
                }
            }
        }
    }

    fn set_bigram_weights_matrix(
        bigram_weights_matrix: &mut [[f32; 30]; 30],
        bigram_weights_type_matrix: &mut [[Vec<StatTypes>; 30]; 30],
    )
    {
        let bigram_stat_type = StatTypes::bigrams();

        for i in 0 .. 30
        {
            for j in 0 .. 30
            {
                for stat_type in bigram_stat_type.as_slice()
                {
                    let predicate = stat_type.get_predicate_fn();
                    let weight = stat_type.get_weight();

                    if predicate(&[i as u8, j as u8])
                    {
                        bigram_weights_matrix[i][j] *= weight;
                        bigram_weights_type_matrix[i][j].push(*stat_type);
                    }
                }
            }
        }
    }

    fn set_trigram_weights_matrix(
        trigram_weights_matrix: &mut [[[f32; 30]; 30]; 30],
        trigram_weights_type_matrix: &mut [[[Vec<StatTypes>; 30]; 30]; 30],
    )
    {
        let bigram_stat_type = StatTypes::trigrams();

        for i in 0 .. 30
        {
            for j in 0 .. 30
            {
                for k in 0 .. 30
                {
                    for stat_type in bigram_stat_type.as_slice()
                    {
                        let predicate = stat_type.get_predicate_fn();
                        let weight = stat_type.get_weight();

                        if predicate(&[i as u8, j as u8, k as u8])
                        {
                            trigram_weights_matrix[i][j][k] *= weight;
                            trigram_weights_type_matrix[i][j][k].push(*stat_type);
                        }
                    }
                }
            }
        }
    }
}
