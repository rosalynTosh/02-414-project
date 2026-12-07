use std::{fs, io::{self, Write}, println, time::Instant};

use project_02_414::{PatternMatcher, TextMatcher, pattern_matchers::{kmp_via_dfa::KmpDfaMatcher, kmp_via_spm::KmpSpmMatcher, naive::NaiveMatcher as NaivePatternMatcher, shift_and::ShiftAndMatcher, z_algorithm::ZAlgorithmMatcher}, text_matchers::{naive::NaiveMatcher as NaiveTextMatcher, suffix_tree::SuffixTreeMatcher}};
use rand::seq::SliceRandom;

const HIGH_BITS: usize = 8;
const LOW_BITS: usize = 8;
const LOW_BITS_COUNT: usize = 4;
const CASE_MULTIPLICITY: usize = 4;

#[derive(Debug)]
enum Algorithm {
    NaivePatternMatcher,
    ZAlgorithmMatcher,
    KmpDfaMatcher,
    KmpSpmMatcher,
    ShiftAndMatcher,
    NaiveTextMatcher,
    SuffixTreeMatcher,
}

#[derive(Debug)]
enum Mode {
    Zeroes,
    InfrequentOnes,
    Bits,
    Nibbles,
    Bytes,
}

fn next_byte(mode: &Mode) -> u8 {
    match mode {
        Mode::Zeroes => 0u8,
        Mode::InfrequentOnes => (rand::random_range(0..=16u8) == 0) as u8,
        Mode::Bits => rand::random_range(0..=1u8),
        Mode::Nibbles => rand::random_range(0..=0xfu8),
        Mode::Bytes => rand::random_range(0..=0xffu8),
    }
}

fn main() -> io::Result<()> {
    let mode_arg = std::env::args().nth(1);
    let mode= match mode_arg.as_deref() {
        Some("zeroes") => Mode::Zeroes,
        Some("infrequent_ones") => Mode::InfrequentOnes,
        Some("bits") => Mode::Bits,
        Some("nibbles") => Mode::Nibbles,
        Some("bytes") => Mode::Bytes,
        _ => panic!("Second argument must be one of: zeroes | infrequent_ones | bits | nibbles | bytes"),
    };

    let benchmark_file_name = chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S%.3f.log").to_string();
    let mut file = fs::OpenOptions::new().create_new(true).write(true).open(benchmark_file_name)?;

    let mut cases: Vec<Vec<u8>> = Vec::new();

    for i in 0..(1usize << HIGH_BITS) {
        let high_mask = i << LOW_BITS;

        for _ in 0..LOW_BITS_COUNT {
            let size = high_mask | rand::random_range(0..(1usize << LOW_BITS));

            for _ in 0..CASE_MULTIPLICITY {
                let mut bytestring: Vec<u8> = Vec::with_capacity(size);

                for _ in 0..size {
                    bytestring.push(next_byte(&mode));
                }

                cases.push(bytestring);
            }
        }
    }

    let mut trials: Vec<(Algorithm, &[u8])> = Vec::new();

    for case in &cases {
        trials.push((Algorithm::NaivePatternMatcher, case));
        trials.push((Algorithm::ZAlgorithmMatcher, case));
        trials.push((Algorithm::KmpDfaMatcher, case));
        trials.push((Algorithm::KmpSpmMatcher, case));
        trials.push((Algorithm::ShiftAndMatcher, case));
        trials.push((Algorithm::NaiveTextMatcher, case));
        trials.push((Algorithm::SuffixTreeMatcher, case));
    }
    
    trials.shuffle(&mut rand::rng());

    for (i, (algo, string)) in trials.iter().enumerate() {
        println!("({}/{})\t{:?} on size {}", i, trials.len(), algo, string.len());

        macro_rules! pattern_algo_case {
            ( $Matcher:ident ) => {
                {
                    let start_time = Instant::now();

                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);
                    let _ = $Matcher::from_pattern(&string);

                    let finish_time = Instant::now();

                    file.write_all(format!("{}\t{}\t{}\n", stringify!($Matcher), string.len(), ((finish_time - start_time).as_nanos() as f64) / 8.0).as_bytes())?;
                }
            };
        }

        macro_rules! text_algo_case {
            ( $Matcher:ident ) => {
                {
                    let start_time = Instant::now();

                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let _ = $Matcher::from_text(&string);
                    let matcher = $Matcher::from_text(&string);

                    let finish_time = Instant::now();

                    if matcher.is_some() {
                        file.write_all(format!("{}\t{}\t{}\n", stringify!($Matcher), string.len(), ((finish_time - start_time).as_nanos() as f64) / 8.0).as_bytes())?;
                    }
                }
            };
        }

        match algo {
            Algorithm::NaivePatternMatcher => pattern_algo_case!(NaivePatternMatcher),
            Algorithm::ZAlgorithmMatcher => pattern_algo_case!(ZAlgorithmMatcher),
            Algorithm::KmpDfaMatcher => pattern_algo_case!(KmpDfaMatcher),
            Algorithm::KmpSpmMatcher => pattern_algo_case!(KmpSpmMatcher),
            Algorithm::ShiftAndMatcher => pattern_algo_case!(ShiftAndMatcher),
            Algorithm::NaiveTextMatcher => text_algo_case!(NaiveTextMatcher),
            Algorithm::SuffixTreeMatcher => text_algo_case!(SuffixTreeMatcher),
        }
    }

    Ok(())
}