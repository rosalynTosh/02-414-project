use std::{ffi::{OsStr, OsString}, fs, io, time::Instant};

use project_02_414::{PatternMatcher, TextMatcher, pattern_matchers::{kmp_via_dfa::KmpDfaMatcher, kmp_via_spm::KmpSpmMatcher, naive::NaiveMatcher as NaivePatternMatcher, shift_and::ShiftAndMatcher, z_algorithm::ZAlgorithmMatcher}, text_matchers::{naive::NaiveMatcher as NaiveTextMatcher, suffix_tree::SuffixTreeMatcher}};

fn eprint_usage(arg_0: &OsStr) {
    eprintln!("Usage: {} PATTERN_FILE TEXT_FILE", arg_0.to_owned().into_string().unwrap_or_else(|os_string| format!("{:?}", os_string)));
}

const ITER_COUNT: usize = 128;

fn main() -> io::Result<()> {
    let args: Vec<OsString> = std::env::args_os().collect();

    if args.len() != 3 {
        eprint_usage(&args[0]);

        panic!("Wrong number of args");
    }

    let pattern = fs::read(&args[1])?;
    let text = fs::read(&args[2])?;

    macro_rules! time_pattern_matcher {
        ( $Matcher:ident ) => {
            {
                eprintln!("{}:", stringify!($Matcher));

                let mut init_times: Vec<u128> = Vec::new();
                let mut iter_setup_times: Vec<u128> = Vec::new();
                let mut iter_output_times: Vec<u128> = Vec::new();
                for _ in 0..ITER_COUNT {
                    let start_time = Instant::now();

                    let pattern_matcher = $Matcher::from_pattern(&pattern);

                    let post_init_time = Instant::now();

                    match pattern_matcher {
                        Some(matcher) => {
                            let indices = matcher.find_indices_in(&text);

                            let post_iter_setup_time = Instant::now();

                            let _ = indices.count();

                            let post_iter_output_time = Instant::now();

                            iter_setup_times.push((post_iter_setup_time - post_init_time).as_nanos());
                            iter_output_times.push((post_iter_output_time - post_iter_setup_time).as_nanos());
                        }
                        None => {}
                    }

                    init_times.push((post_init_time - start_time).as_nanos());
                }

                dbg!(init_times.iter().sum::<u128>());
                dbg!(iter_setup_times.iter().sum::<u128>());
                dbg!(iter_output_times.iter().sum::<u128>());
            }
        };
    }

    macro_rules! time_text_matcher {
        ( $Matcher:ident ) => {
            {
                eprintln!("{}:", stringify!($Matcher));

                let mut init_times: Vec<u128> = Vec::new();
                let mut iter_setup_times: Vec<u128> = Vec::new();
                let mut iter_output_times: Vec<u128> = Vec::new();
                for _ in 0..ITER_COUNT {
                    let start_time = Instant::now();

                    let pattern_matcher = $Matcher::from_text(&text);

                    let post_init_time = Instant::now();

                    match pattern_matcher {
                        Some(matcher) => {
                            let indices = matcher.find_indices_of(&pattern);

                            let post_iter_setup_time = Instant::now();

                            let _ = indices.count();

                            let post_iter_output_time = Instant::now();

                            iter_setup_times.push((post_iter_setup_time - post_init_time).as_nanos());
                            iter_output_times.push((post_iter_output_time - post_iter_setup_time).as_nanos());
                        }
                        None => {}
                    }

                    init_times.push((post_init_time - start_time).as_nanos());
                }

                dbg!(init_times.iter().sum::<u128>());
                dbg!(iter_setup_times.iter().sum::<u128>());
                dbg!(iter_output_times.iter().sum::<u128>());
            }
        };
    }

    time_pattern_matcher!(NaivePatternMatcher);
    time_pattern_matcher!(ZAlgorithmMatcher);
    time_pattern_matcher!(KmpDfaMatcher);
    time_pattern_matcher!(KmpSpmMatcher);
    time_pattern_matcher!(ShiftAndMatcher);

    time_text_matcher!(NaiveTextMatcher);
    time_text_matcher!(SuffixTreeMatcher);

    Ok(())
}