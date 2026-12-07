use std::{fs, io::{self, Write}, println, time::Instant};

use project_02_414::{PatternMatcher, TextMatcher, pattern_matchers::{kmp_via_dfa::KmpDfaMatcher, kmp_via_spm::KmpSpmMatcher, naive::NaiveMatcher as NaivePatternMatcher, shift_and::ShiftAndMatcher, z_algorithm::ZAlgorithmMatcher}, text_matchers::{naive::NaiveMatcher as NaiveTextMatcher, suffix_tree::SuffixTreeMatcher}};
use rand::seq::SliceRandom;

const CASES_COUNT: usize = 1024;
const CASES_AVG_LOG_BITS: usize = 14;
const CASES_MAX_LOG_BITS: usize = 16;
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

fn main() -> io::Result<()> {
    let benchmark_file_name = chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S%.3f.log").to_string();
    let mut file = fs::OpenOptions::new().create_new(true).write(true).open(benchmark_file_name)?;

    let mut cases: Vec<Vec<bool>> = vec![Vec::new()];

    for i in 0..CASES_COUNT {
        let size = loop {
            let mut size = 1;

            while rand::random_range(0..CASES_AVG_LOG_BITS) != 0 {
                size *= 2;
                size += rand::random_range(0..2usize);
            }

            if size < (1usize << CASES_MAX_LOG_BITS) {
                break size;
            }
        };

        println!("({}/{})\t {}", i, CASES_COUNT, size);

        let mut bitstring: Vec<bool> = Vec::with_capacity(size);

        for _ in 0..size {
            bitstring.push(rand::random_range(0..1usize) != 0);
        }

        cases.push(bitstring);
    }

    let mut trials: Vec<(Algorithm, &[bool])> = Vec::new();

    for case in &cases {
        for _ in 0..CASE_MULTIPLICITY {
            trials.push((Algorithm::NaivePatternMatcher, case));
            trials.push((Algorithm::ZAlgorithmMatcher, case));
            trials.push((Algorithm::KmpDfaMatcher, case));
            trials.push((Algorithm::KmpSpmMatcher, case));
            trials.push((Algorithm::ShiftAndMatcher, case));
            trials.push((Algorithm::NaiveTextMatcher, case));
            trials.push((Algorithm::SuffixTreeMatcher, case));
        }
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

                    file.write_all(format!("{} {} 8 {}\n", stringify!($Matcher), string.len(), (finish_time - start_time).as_nanos()).as_bytes())?;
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
                        file.write_all(format!("{} {} 8 {}\n", stringify!($Matcher), string.len(), (finish_time - start_time).as_nanos()).as_bytes())?;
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