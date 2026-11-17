use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::HashMap;

pub struct LayoutGeneratorLazy {}
impl LayoutGeneratorLazy
{
    fn combinations(chars: &[char; 30]) -> Vec<[char; 3]>
    {
        let triplets = chars
            .iter()
            .combinations(3)
            .map(|combo| [*combo[0], *combo[1], *combo[2]])
            .collect();

        triplets
    }

    pub fn combinations_score_total(
        chars: &[char; 30],
        bigrams: &HashMap<String, f32>,
        trigrams: &HashMap<String, f32>,
    ) -> Vec<([char; 3], f32)>
    {
        let combinations = Self::combinations(chars);

        let mut totals = Vec::new();

        for combination in combinations
        {
            let b0 = format!("{}{}", combination[0], combination[1]);
            let b1 = format!("{}{}", combination[0], combination[2]);
            let b2 = format!("{}{}", combination[1], combination[0]);
            let b3 = format!("{}{}", combination[1], combination[2]);
            let b4 = format!("{}{}", combination[2], combination[0]);
            let b5 = format!("{}{}", combination[2], combination[1]);

            let t0 = format!("{}{}{}", combination[0], combination[1], combination[2]);
            let t1 = format!("{}{}{}", combination[0], combination[2], combination[1]);
            let t2 = format!("{}{}{}", combination[1], combination[0], combination[2]);
            let t3 = format!("{}{}{}", combination[1], combination[2], combination[0]);
            let t4 = format!("{}{}{}", combination[2], combination[0], combination[1]);
            let t5 = format!("{}{}{}", combination[2], combination[1], combination[0]);

            let t6 = format!("{}{}{}", combination[0], combination[1], combination[0]);
            let t7 = format!("{}{}{}", combination[0], combination[2], combination[0]);
            let t8 = format!("{}{}{}", combination[1], combination[0], combination[1]);
            let t9 = format!("{}{}{}", combination[1], combination[2], combination[1]);
            let t10 = format!("{}{}{}", combination[2], combination[0], combination[2]);
            let t11 = format!("{}{}{}", combination[2], combination[1], combination[2]);

            let f0 = bigrams.get(&b0).unwrap_or(&0.0);
            let f1 = bigrams.get(&b1).unwrap_or(&0.0);
            let f2 = bigrams.get(&b2).unwrap_or(&0.0);
            let f3 = bigrams.get(&b3).unwrap_or(&0.0);
            let f4 = bigrams.get(&b4).unwrap_or(&0.0);
            let f5 = bigrams.get(&b5).unwrap_or(&0.0);

            let s0 = trigrams.get(&t0).unwrap_or(&0.0);
            let s1 = trigrams.get(&t1).unwrap_or(&0.0);
            let s2 = trigrams.get(&t2).unwrap_or(&0.0);
            let s3 = trigrams.get(&t3).unwrap_or(&0.0);
            let s4 = trigrams.get(&t4).unwrap_or(&0.0);
            let s5 = trigrams.get(&t5).unwrap_or(&0.0);

            let s6 = trigrams.get(&t6).unwrap_or(&0.0);
            let s7 = trigrams.get(&t7).unwrap_or(&0.0);
            let s8 = trigrams.get(&t8).unwrap_or(&0.0);
            let s9 = trigrams.get(&t9).unwrap_or(&0.0);
            let s10 = trigrams.get(&t10).unwrap_or(&0.0);
            let s11 = trigrams.get(&t11).unwrap_or(&0.0);

            let sum = f0
                + f1
                + f2
                + f3
                + f4
                + f5
                + s0
                + s1
                + s2
                + s3
                + s4
                + s5
                + s6
                + s7
                + s8
                + s9
                + s10
                + s11;

            totals.push((combination, sum));
        }

        totals = totals
            .into_iter()
            .sorted_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal))
            .collect_vec();

        totals
    }

    pub fn iterate_layouts(sets: &[[char; 3]; 4060]) -> Vec<[char; 30]>
    {
        let count = sets.len();
        let mut vec = Vec::<[char; 30]>::new();

        let array = [
            '$', '$', '$', '$', '$', '$', '$', 'u', 'o', 'y', '$', '$', '$', '$', '$', '$', '$',
            'e', 'a', 'i', '$', '$', '$', '$', '$', '$', '$', ',', '.', ';',
        ];

        let mut a = 0;
        while a < count / 10
        {
            let mut aa = array;
            let sa = sets[a];

            if Self::contains_any(&aa, &sa)
            {
                a += 1;

                continue;
            }

            aa[0] = sa[0];
            aa[10] = sa[1];
            aa[20] = sa[2];

            let mut b = a + 1;
            while b < count / 9
            {
                let mut ab = aa;
                let sb = sets[b];

                if Self::contains_any(&ab, &sb)
                {
                    b += 1;

                    continue;
                }

                ab[1] = sb[0];
                ab[11] = sb[1];
                ab[21] = sb[2];

                let mut c = b + 1;
                while c < count / 8
                {
                    let mut ac = ab;
                    let sc = sets[c];

                    if Self::contains_any(&ac, &sc)
                    {
                        c += 1;

                        continue;
                    }

                    ac[2] = sc[0];
                    ac[12] = sc[1];
                    ac[22] = sc[2];

                    let mut d = c + 1;
                    while d < count / 7
                    {
                        let mut ad = ac;
                        let sd = sets[d];

                        if Self::contains_any(&ad, &sd)
                        {
                            d += 1;

                            continue;
                        }

                        ad[3] = sd[0];
                        ad[13] = sd[1];
                        ad[23] = sd[2];

                        let mut e = d + 1;
                        while e < count / 6
                        {
                            let mut ae = ad;
                            let se = sets[e];

                            if Self::contains_any(&ae, &se)
                            {
                                e += 1;

                                continue;
                            }

                            ae[4] = se[0];
                            ae[14] = se[1];
                            ae[24] = se[2];

                            let mut f = e + 1;
                            while f < count / 5
                            {
                                let mut af = ae;
                                let sf = sets[f];

                                if Self::contains_any(&af, &sf)
                                {
                                    f += 1;

                                    continue;
                                }

                                af[5] = sf[0];
                                af[15] = sf[1];
                                af[25] = sf[2];

                                let mut g = f + 1;
                                while g < count / 4
                                {
                                    let mut ag = af;
                                    let sg = sets[g];

                                    if Self::contains_any(&ag, &sg)
                                    {
                                        g += 1;

                                        continue;
                                    }

                                    ag[6] = sg[0];
                                    ag[16] = sg[1];
                                    ag[26] = sg[2];

                                    vec.push(ag);

                                    /*for h in g + 1 .. count / 3
                                    {
                                        let mut ah = ag;
                                        let sh = sets[h];

                                        if Self::contains_any(&ah, &sh)
                                        {
                                            continue;
                                        }

                                        ah[7] = sh[0];
                                        ah[17] = sh[1];
                                        ah[27] = sh[2];

                                        for i in h + 1 .. count / 2
                                        {
                                            let mut ai = ah;
                                            let si = sets[i];

                                            if Self::contains_any(&ai, &si)
                                            {
                                                continue;
                                            }

                                            ai[8] = si[0];
                                            ai[18] = si[1];
                                            ai[28] = si[2];

                                            for j in i + 1 .. count
                                            {
                                                let mut aj = ai;
                                                let sj = sets[j];

                                                if Self::contains_any(&aj, &sj)
                                                {
                                                    continue;
                                                }

                                                aj[9] = sj[0];
                                                aj[19] = sj[1];
                                                aj[29] = sj[2];

                                                vec.push(aj);
                                            }
                                        }
                                    }*/

                                    g += 1;
                                }

                                f += 1;
                            }

                            e += 1;
                        }

                        d += 1;
                    }

                    c += 1;
                }

                b += 1;
            }

            a += 1;
        }

        vec
    }

    #[inline]
    const fn contains_any(s0: &[char], s1: &[char; 3]) -> bool
    {
        let mut i = 0;
        while i < 30
        {
            if s0[i] == s1[0] || s0[i] == s1[1] || s0[i] == s1[2]
            {
                return true;
            }

            i += 1;
        }

        false
    }
}
