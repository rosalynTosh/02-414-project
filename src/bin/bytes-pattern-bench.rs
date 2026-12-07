use std::{fs, io::{self, Write}, println, time::Instant};

use project_02_414::{PatternMatcher, pattern_matchers::{kmp_via_dfa::KmpDfaMatcher, kmp_via_spm::KmpSpmMatcher, naive::NaiveMatcher, shift_and::ShiftAndMatcher, z_algorithm::ZAlgorithmMatcher}};
use rand::seq::SliceRandom;

const TEXT_HIGH_BITS: usize = 4;
const TEXT_LOW_BITS: usize = 12;
const TEXT_LOW_BITS_COUNT: usize = 4;
const CASE_MULTIPLICITY: usize = 4;

#[derive(Debug)]
enum Algorithm {
    NaiveMatcher,
    ZAlgorithmMatcher,
    KmpDfaMatcher,
    KmpSpmMatcher,
    ShiftAndMatcher,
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

    let mut texts: Vec<Vec<u8>> = vec![Vec::new()];

    for i in 0..(1usize << TEXT_HIGH_BITS) {
        let high_mask = i << TEXT_LOW_BITS;

        for _ in 0..TEXT_LOW_BITS_COUNT {
            let size = high_mask | rand::random_range(0..(1usize << TEXT_LOW_BITS));

            let mut bytestring: Vec<u8> = Vec::with_capacity(size);

            for _ in 0..size {
                bytestring.push(next_byte(&mode));
            }

            texts.push(bytestring);
        }
    }

    let mut text_patterns: Vec<(&[u8], Vec<Vec<u8>>)> = Vec::with_capacity(texts.len());

    for (i, text) in texts.iter().enumerate() {
        println!("({}/{})", i, texts.len());

        let mut log_2_size: usize = 0;
        let mut i: usize = 1;
        while i < text.len() {
            log_2_size += 1;
            i *= 2;
        }

        let pattern_sizes = log_2_size + 1;

        let mut patterns: Vec<Vec<u8>> = Vec::with_capacity(pattern_sizes);

        for _ in 0..pattern_sizes {
            let log_size = rand::random_range(0..=log_2_size);
            let mut size: usize = 1;
            for _ in 0..log_size {
                size *= 2;
                size += rand::random_range(0..2usize);
            }

            for _ in 0..CASE_MULTIPLICITY {
                let mut bytestring: Vec<u8> = Vec::with_capacity(size);

                for _ in 0..size {
                    bytestring.push(next_byte(&mode));
                }

                patterns.push(bytestring);
            }
        }

        text_patterns.push((text, patterns));
    }

    let mut trials: Vec<(Algorithm, &[u8], &[u8])> = Vec::new();

    for (i, (text, patterns)) in text_patterns.iter().enumerate() {
        println!("({}/{}) {} {}", i, text_patterns.len(), text.len(), patterns.len());

        for pattern in patterns {
            trials.push((Algorithm::NaiveMatcher, text, pattern));
            trials.push((Algorithm::ZAlgorithmMatcher, text, pattern));
            trials.push((Algorithm::KmpDfaMatcher, text, pattern));
            trials.push((Algorithm::KmpSpmMatcher, text, pattern));
            trials.push((Algorithm::ShiftAndMatcher, text, pattern));
        }
    }

    trials.shuffle(&mut rand::rng());

    for (i, (algo, text, pattern)) in trials.iter().enumerate() {
        println!("({}/{})\t{:?} on text size {}, pattern size {}", i, trials.len(), algo, text.len(), pattern.len());

        macro_rules! pattern_algo_case {
            ( $Matcher:ident ) => {
                {
                    let pattern_matcher = $Matcher::from_pattern(&pattern);

                    if let Some(matcher) = pattern_matcher {
                        let start_time = Instant::now();

                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let _ = matcher.find_indices_in(&text).count();
                        let count = matcher.find_indices_in(&text).count();

                        let finish_time = Instant::now();

                        file.write_all(format!("{}\t{}\t{}\t{}\t{}\n", stringify!($Matcher), text.len(), pattern.len(), count, ((finish_time - start_time).as_nanos() as f64) / 8.0).as_bytes())?;
                    }
                }
            };
        }

        match algo {
            Algorithm::NaiveMatcher => pattern_algo_case!(NaiveMatcher),
            Algorithm::ZAlgorithmMatcher => pattern_algo_case!(ZAlgorithmMatcher),
            Algorithm::KmpDfaMatcher => pattern_algo_case!(KmpDfaMatcher),
            Algorithm::KmpSpmMatcher => pattern_algo_case!(KmpSpmMatcher),
            Algorithm::ShiftAndMatcher => pattern_algo_case!(ShiftAndMatcher),
        }
    }

    Ok(())
}