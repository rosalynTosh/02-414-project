use std::{fs, io::{self, Write}, println, time::Instant};

use project_02_414::{TextMatcher, text_matchers::{naive::NaiveMatcher, suffix_tree::SuffixTreeMatcher}};
use rand::seq::SliceRandom;

const TEXTS_COUNT: usize = 256;
const TEXTS_MIN_LOG_BITS: usize = 3;
const TEXTS_AVG_LOG_BITS: usize = 12;
const TEXTS_MAX_LOG_BITS: usize = 16;
const PATTERNS_PER_SIZE: usize = 16;
const CASE_MULTIPLICITY: usize = 1;

enum Algorithm<'t> {
    NaiveMatcher(Option<NaiveMatcher<'t, bool>>),
    SuffixTreeMatcher(Option<SuffixTreeMatcher<'t, bool>>),
}

fn main() -> io::Result<()> {
    let benchmark_file_name = chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S%.3f.log").to_string();
    let mut file = fs::OpenOptions::new().create_new(true).write(true).open(benchmark_file_name)?;

    let mut text_sizes: Vec<usize> = (0usize..TEXTS_MIN_LOG_BITS).collect();

    for _ in 0..(TEXTS_COUNT - text_sizes.len()) {
        let size = loop {
            let mut size = 1;

            while rand::random_range(0..TEXTS_AVG_LOG_BITS) != 0 || size < (1usize << TEXTS_MIN_LOG_BITS) {
                size *= 2;
                size += rand::random_range(0..2usize);
            }

            if size < (1usize << TEXTS_MAX_LOG_BITS) {
                break size;
            }
        };

        text_sizes.push(size);
    }

    let mut texts: Vec<Vec<bool>> = Vec::new();

    for (i, size) in text_sizes.into_iter().enumerate() {
        println!("({}/{})\t {}", i, TEXTS_COUNT, size);

        let mut bitstring: Vec<bool> = Vec::with_capacity(size);

        for _ in 0..size {
            bitstring.push(rand::random_range(0..2usize) != 0);
        }

        texts.push(bitstring);
    }

    let mut text_patterns: Vec<(&[bool], Vec<Vec<bool>>)> = Vec::with_capacity(texts.len());

    for (i, text) in texts.iter().enumerate() {
        println!("({}/{})", i, TEXTS_COUNT);

        let mut log_2_size: usize = 0;
        let mut i: usize = 1;
        while i < text.len() {
            log_2_size += 1;
            i *= 2;
        }

        let pattern_sizes = log_2_size + 1;

        let mut patterns: Vec<Vec<bool>> = Vec::with_capacity(pattern_sizes * PATTERNS_PER_SIZE);

        for _ in 0..pattern_sizes {
            let log_size = rand::random_range(0..=log_2_size);
            let mut size: usize = 1;
            for _ in 0..log_size {
                size *= 2;
                size += rand::random_range(0..2usize);
            }

            for _ in 0..PATTERNS_PER_SIZE {
                let mut bitstring: Vec<bool> = Vec::with_capacity(size);

                for _ in 0..size {
                    bitstring.push(rand::random_range(0..1usize) != 0);
                }

                patterns.push(bitstring);
            }
        }

        text_patterns.push((text, patterns));
    }

    let mut matcher_patterns: Vec<(Algorithm, &[bool], &[Vec<bool>])> = Vec::with_capacity(text_patterns.len() * 2);

    for (text, patterns) in &text_patterns {
        matcher_patterns.push((Algorithm::NaiveMatcher(NaiveMatcher::from_text(text)), text, patterns));
        matcher_patterns.push((Algorithm::SuffixTreeMatcher(SuffixTreeMatcher::from_text(text)), text, patterns));
    }

    let mut trials: Vec<(&Algorithm, &[bool], &[bool])> = Vec::new();

    for (i, (matcher, text, patterns)) in matcher_patterns.iter().enumerate() {
        println!("({}/{}) {} {}", i, matcher_patterns.len(), text.len(), patterns.len());

        for pattern in *patterns {
            for _ in 0..CASE_MULTIPLICITY {
                trials.push((&matcher, text, pattern));
            }
        }
    }

    trials.shuffle(&mut rand::rng());

    for (i, (algo, text, pattern)) in trials.iter().enumerate() {
        macro_rules! text_algo_case {
            ( $name:expr, $text_matcher:expr ) => {
                {
                    println!("({}/{})\t{} on text size {}, pattern size {}", i, trials.len(), $name, text.len(), pattern.len());

                    if let Some(matcher) = $text_matcher {
                        let start_time = Instant::now();

                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let _ = matcher.find_indices_of(&pattern).count();
                        let count = matcher.find_indices_of(&pattern).count();

                        let finish_time = Instant::now();

                        file.write_all(format!("{} {} {} {} 8 {}\n", $name, text.len(), pattern.len(), count, (finish_time - start_time).as_nanos()).as_bytes())?;
                    }
                }
            };
        }

        match algo {
            Algorithm::NaiveMatcher(matcher) => text_algo_case!("NaiveMatcher", matcher),
            Algorithm::SuffixTreeMatcher(matcher) => text_algo_case!("SuffixTreeMatcher", matcher),
        }
    }

    Ok(())
}