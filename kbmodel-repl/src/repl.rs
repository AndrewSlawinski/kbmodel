use crate::flags::{
    Analyze,
    Compare,
    Ngram,
    Rank,
    Sfbs,
    Sfts,
};
use itertools::Itertools;
use kbmodel_core::analysis::Analysis;
use kbmodel_core::config::config::Config;
use kbmodel_core::layout::layout::Layout;
use kbmodel_core::session::{
    Session,
    SessionError,
};
use kbmodel_core::stats::predicates::Predicates;
use kbmodel_core::stats::statistics::Statistics;
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;

pub struct Repl
{
    session: Session,
}

impl Repl
{
    /// Build the REPL over a session loaded from a resolved data
    /// directory. IO failures surface as [`SessionError`] instead of
    /// panicking — the caller decides how to report them.
    pub fn new(data_dir: &Path) -> Result<Self, SessionError>
    {
        let language = Config::default().info.language;

        Ok(Self {
            session: Session::load(data_dir, language.as_str())?,
        })
    }

    /// Read one line from stdin. `None` means EOF — the input side
    /// closed (Ctrl-D, or a piped stream that ended) — and the caller
    /// should stop instead of reading the same closed stream forever.
    pub fn readline() -> io::Result<Option<String>>
    {
        use std::io::Write;

        let mut buf = String::new();

        write!(io::stdout(), "> ")?;

        io::stdout().flush()?;

        let read = io::stdin().read_line(&mut buf)?;

        if read == 0
        {
            return Ok(None);
        }

        Ok(Some(buf))
    }

    pub fn run(&mut self) -> io::Result<()>
    {
        loop
        {
            let Some(line) = Repl::readline()?
            else
            {
                return Ok(());
            };
            let line = line.trim();

            if line.is_empty()
            {
                continue;
            }

            match (&mut *self).respond(line)
            {
                | Ok(false) => continue,
                | Ok(true) =>
                {
                    println!("Exiting analyzer...");

                    return Ok(());
                },
                | Err(err) => println!("{err}"),
            }
        }
    }

    fn respond(&mut self, line: &str) -> Result<bool, String>
    {
        use crate::flags::Repl;
        use crate::flags::ReplCmd::*;

        let args = shlex::split(line)
            .ok_or("Invalid quotations")?
            .into_iter()
            .map(std::ffi::OsString::from)
            .collect_vec();

        let flags = Repl::from_vec(args).map_err(|e| e.to_string())?;

        match flags.subcommand
        {
            | Analyze(o) => self.analyze(o),
            | Compare(o) => self.compare(o),
            | Rank(o) => self.rank(o),
            | Sfbs(o) => self.sfbs(o),
            | Sfts(o) => self.sfts(o),
            | Ngram(o) => self.ngram(o),
            | Quit(_) =>
            {
                return Ok(true);
            },
        };

        Ok(false)
    }

    fn compare(&mut self, o: Compare)
    {
        let name0 = o.name1;
        let name1 = o.name2;

        let l0 = self.layout_by_name(name0.as_str());
        let l1 = self.layout_by_name(name1.as_str());

        if l0.is_none() || l1.is_none()
        {
            return;
        }

        let s0 = self.analyze_preformat(&l0.unwrap());
        let s1 = self.analyze_preformat(&l1.unwrap());

        let heatmap =
            s0.1.map
                .iter()
                .zip(&s1.1.map)
                .map(|(a, b)| format!("\t{:17}{a}{:5}{b}", "", ""))
                .collect_vec()
                .join("\n");

        let st0 = format!("\n\n{}", s0.0.table_format());
        let st1 = format!("\n\n{}", s1.0.table_format());

        let stats = st0
            .split("\n")
            .zip(st1.split("\n"))
            .map(|(a, b)| {
                if !a.contains("\t")
                {
                    (&a.get(0 .. 28.min(a.len())).unwrap_or("")).to_string()
                }
                else
                {
                    format!(
                        "{}{}{:6}{}",
                        &a.get(0 .. 16.min(a.len())).unwrap_or(""),
                        &a.get(a.len().saturating_sub(28) .. a.len()).unwrap_or(""),
                        "",
                        &b.get(b.len().saturating_sub(28) .. b.len()).unwrap_or("")
                    )
                }
            })
            .collect_vec()
            .join("\n");

        let mut result = format!("\n\t\t\t {name0:20}{:6}{name1}\n", "");

        result.push_str(heatmap.as_str());
        result.push_str(&stats.as_str()[0 .. (stats.len() - 1)]);

        println!("{result}");
    }

    fn analyze_preformat(&self, layout: &Layout) -> (Statistics, HeatMap)
    {
        let analysis = Analysis::new(layout, &self.session.language_data, false);

        let heatmap = HeatMap::new(&self.session.language_data.characters, &layout.matrix);

        (analysis.stats, heatmap)
    }

    fn analyze(&mut self, o: Analyze)
    {
        let name = o.name_or_number.as_str();
        let layout = self.layout_by_name(name);

        if (&layout).is_none()
        {
            return;
        }

        let layout = layout.unwrap();

        let l = self.analyze_preformat(&layout);

        let stats = l.0;

        let layout_str = l.1.map.iter().map(|x| format!("\t\t\t {x}")).join("\n");

        let analysis = format!("{layout}\n\n{stats}");

        println!("{}", format!("{layout_str}\n\n{stats}"));

        let mut file =
            File::create("./static/layouts/analysis/".to_owned() + name + ".txt").unwrap();
        file.write(analysis.to_string().as_bytes()).unwrap();
    }

    pub fn rank(&self, rank: Rank)
    {
        // The parallelism lives inside core (Session::rank_all); the
        // adapter only sorts and renders.
        let mut v = self.session.rank_all();

        v.sort_by(|(_, s0), (_, s1)| {
            if rank.asc.unwrap_or(true)
            {
                s1.partial_cmp(s0).unwrap()
            }
            else
            {
                s0.partial_cmp(s1).unwrap()
            }
        });

        v.iter().for_each(|(n, s)| println!("{n:18} {s:.5}"));
    }

    fn sfbs(&self, o: Sfbs)
    {
        match self.layout_by_name(o.name.as_str())
        {
            | None =>
            {
                println!("Layout \"{}\" does not exist.", o.name)
            },
            | Some(layout) =>
            {
                let top_n = o.count.unwrap_or(10).min(48);

                let mut v = Vec::new();

                for i in 0 .. 30
                {
                    for j in 0 .. 30
                    {
                        if Predicates::is_same_finger_gram(&[i as u8, j as u8])
                        {
                            let c0 = layout.matrix[i];
                            let c1 = layout.matrix[j];

                            if [c0, c1].iter().any(char::is_ascii_punctuation)
                            {
                                continue;
                            }

                            let bigram = format!("{c0}{c1}");
                            let freq = self
                                .session
                                .language_data
                                .bigrams
                                .get(&bigram)
                                .unwrap_or(&0.);

                            v.push((bigram, freq));
                        }
                    }
                }

                v.sort_by(|(_, f0), (_, f1)| f1.partial_cmp(f0).unwrap());

                println!("Top {top_n} SFBs for {}:\n", o.name);

                v.iter()
                    .take(top_n)
                    .for_each(|(s, f)| println!("{} {:.5}\n", s, *f * 100.));
            },
        };
    }

    fn sfts(&self, o: Sfts)
    {
        match self.layout_by_name(o.name.as_str())
        {
            | None =>
            {
                println!("Layout \"{}\" does not exist.", o.name)
            },
            | Some(layout) =>
            {
                let top_n = o.count.unwrap_or(10).min(48);

                let mut v = Vec::new();

                for i in 0 .. 30
                {
                    for j in 0 .. 30
                    {
                        for k in 0 .. 30
                        {
                            if Predicates::is_same_finger_gram(&[i as u8, j as u8, k as u8])
                            {
                                let c0 = layout.matrix[i];
                                let c1 = layout.matrix[j];
                                let c2 = layout.matrix[k];

                                if [c0, c1, c2].iter().any(char::is_ascii_punctuation)
                                {
                                    continue;
                                }

                                let trigram = format!("{c0}{c1}{c2}");
                                let freq = self
                                    .session
                                    .language_data
                                    .trigrams
                                    .get(&trigram)
                                    .unwrap_or(&0.);

                                v.push((trigram, freq));
                            }
                        }
                    }
                }

                v.sort_by(|(_, f0), (_, f1)| f1.partial_cmp(f0).unwrap());

                println!("Top {top_n} SFTs for {}:\n", o.name);

                v.iter()
                    .take(top_n)
                    .for_each(|(s, f)| println!("{} {:.5}\n", s, *f * 100.));
            },
        }
    }

    pub fn ngram(&mut self, ngram: Ngram)
    {
        let ngram = ngram.ngram;

        match ngram.chars().count()
        {
            | 1 =>
            {
                let c = ngram.chars().next().unwrap();
                let p = self
                    .session
                    .language_data
                    .characters
                    .get(&format!("{c}"))
                    .unwrap_or(&0.)
                    * 100.;

                println!("{ngram}: {p:.3}%")
            },
            | 2 =>
            {
                let chars = ngram.chars().collect_vec();
                let p0 = self
                    .session
                    .language_data
                    .bigrams
                    .get(&ngram)
                    .unwrap_or(&0.0)
                    * 100.;

                let s01 = self
                    .session
                    .language_data
                    .skipgrams
                    .get(&ngram)
                    .unwrap_or(&0.0)
                    * 100.;
                let s02 = self
                    .session
                    .language_data
                    .skipgrams2
                    .get(&ngram)
                    .unwrap_or(&0.0)
                    * 100.;
                let s03 = self
                    .session
                    .language_data
                    .skipgrams3
                    .get(&ngram)
                    .unwrap_or(&0.0)
                    * 100.;

                let mut d0 = 0.;

                self.idk(&chars, &mut d0);

                if chars[0] == chars[1]
                {
                    println!(
                        "[bigram]: {p0:.3}%\n\
                    [disjoint]: {d0:.3}%\n\
                    [skip1]: {s01:.3}%\n\
                    [skip2]: {s02:.3}%\n\
                    [skip3]: {s03:.3}%",
                    )
                }
                else
                {
                    let b1: String = ngram.chars().rev().collect();
                    let p1 = self.session.language_data.bigrams.get(&b1).unwrap_or(&0.0) * 100.;

                    let s11 = self
                        .session
                        .language_data
                        .skipgrams
                        .get(&b1)
                        .unwrap_or(&0.0)
                        * 100.;
                    let s12 = self
                        .session
                        .language_data
                        .skipgrams2
                        .get(&b1)
                        .unwrap_or(&0.0)
                        * 100.;
                    let s13 = self
                        .session
                        .language_data
                        .skipgrams3
                        .get(&b1)
                        .unwrap_or(&0.0)
                        * 100.;

                    let mut d1 = 0.;

                    self.idk(&chars, &mut d1);

                    /*for c in self.session.language_data.characters.keys()
                    {
                        d1 += self
                            .session
                            .language_data
                            .trigrams
                            .get(&format!("{}{}{}", chars[1], c, chars[0]))
                            .unwrap_or(&0.0)
                            * 100.;
                    }*/

                    println!(
                        "[bigram]: {:.5}%\n\
                        \t{ngram}: {p0:.5}%\n\
                        \t{b1}: {p1:.5}%\n\
                        [disjoint]: {:.5}%\n\
                        \t{ngram}: {d0:.5}%\n\
                        \t{b1}: {d1:.5}%\n\
                        [skip1]: {:.5}%\n\
                        \t{ngram}: {s01:.5}%\n\
                        \t{b1}: {s11:.5}%\n\
                        [skip2]: {:.5}%\n\
                        \t{ngram}: {s02:.5}%\n\
                        \t{b1}: {s12:.5}%\n\
                        [skip3]: {:.5}%\n\
                        \t{ngram}: {s03:.5}%\n\
                        \t{b1}: {s13:.5}%",
                        p0 + p1,
                        d0 + d1,
                        s01 + s11,
                        s02 + s12,
                        s03 + s13
                    )
                };
            },
            | 3 =>
            {
                todo!();

                // let trigram: Trigram<char> = ngram.chars().collect_vec().try_into().unwrap();
                //
                // let trigram: NGram<u8, 3> = Trigram();
                //
                // let &(_, occ) = self
                //     .language_data
                //     .trigrams
                //     .iter()
                //     .find(|&&(tf, _)| tf == t)
                //     .unwrap_or(&(t, 0.0));
                //
                // format!("{ngram}: {:.3}%", occ)
            },
            | _ =>
            {
                // Skill issue honestly...
                println!("Invalid ngram! It must be 1, 2 or 3 chars long. ");
            },
        }
    }

    pub fn idk(&mut self, chars: &[char], d: &mut f32)
    {
        for c in self.session.language_data.characters.keys()
        {
            *d += self
                .session
                .language_data
                .trigrams
                .get(&format!("{}{}{}", chars[0], c, chars[1]))
                .unwrap_or(&0.0)
                * 100.;
        }
    }
}

impl Repl
{
    fn layout_by_name(&self, name: &str) -> Option<Layout>
    {
        match self.session.layout(name)
        {
            | Some(layout) => Some(layout.clone()),
            | None =>
            {
                println!("Layout \"{name}\" does not exist.");

                None
            },
        }
    }
}

struct HeatMap
{
    pub map: Vec<String>,
}

impl HeatMap
{
    pub fn heat(c: char, p: f32) -> String
    {
        use ansi_rgb::{
            Colorable,
            rgb,
        };

        let complement = 192. - p * 1720.;
        let complement = complement.max(0.) as u8;

        let heat = rgb(192, complement, complement);

        let formatted = c.to_string().fg(heat);

        format!("{formatted}")
    }

    pub fn new(data: &HashMap<String, f32>, chars: &[char; 30]) -> Self
    {
        let mut maps = Vec::new();
        let mut row = String::new();

        for (i, c) in chars.iter().enumerate()
        {
            if i % 10 == 0 && i != 0
            {
                maps.push(row);

                row = String::new();
            }

            if (i + 5) % 10 == 0
            {
                row.push(' ');
            }

            let p = data.get(&format!("{c}")).unwrap_or(&0.0);

            let heat = Self::heat(*c, *p);

            row.push_str(heat.as_str());
            row.push(' ');
        }

        maps.push(row);

        Self { map: maps }
    }
}
