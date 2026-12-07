use std::{eprintln, ffi::{OsStr, OsString}, fmt::Debug, fs, hash::Hash, io, panic};

use project_02_414::text_matchers::suffix_tree::{SuffixTree, SuffixTreeViewer};

enum Mode {
    Bytes,
    Chars,
    Words,
}

fn eprint_usage(arg_0: &OsStr) {
    eprintln!("Usage: {} MODE FILE_PATH", arg_0.to_owned().into_string().unwrap_or_else(|os_string| format!("{:?}", os_string)));
    eprintln!("Valid modes: bytes | chars | words");
}

fn run_suffix_tree_tools<'u, 's: 'u, T: Eq + Hash + Ord + Copy + Debug, U: Debug + 'u>(string: &'s [T], suffix_tree: SuffixTree<T>, pretty_print_slice: fn(&'u [T]) -> U, parse: fn(&str) -> Option<T>) -> io::Result<()> {
    let mut viewer = SuffixTreeViewer::from_suffix_tree(&suffix_tree);
    let stdin = io::stdin();

    loop {
        println!("Depth: {}", viewer.current_depth());
        println!("Children:");
        for (c, slice) in viewer.children() {
            println!("  {:?} => {:?}", c, pretty_print_slice(&string[slice.0..slice.1]));
        }

        let cmd = {
            let mut input = String::new();
            stdin.read_line(&mut input)?;
            input
        };

        let words: Vec<&str> = cmd.trim().split_whitespace().collect();

        match &words[..] {
            ["root"] => {
                viewer.goto_root();
            }
            ["parent"] => {
                viewer.try_goto_parent();
            }
            ["next", c_str] => {
                match parse(*c_str) {
                    Some(c) => {
                        if viewer.try_goto_child(c).is_none() {
                            eprintln!("No such child");
                        }
                    }
                    None => {
                        eprintln!("Couldn't parse");
                    }
                }
            }
            ["quit"] => {
                break;
            }
            _ => {
                eprintln!("Invalid command");
            }
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<OsString> = std::env::args_os().collect();

    if args.len() != 3 {
        eprint_usage(&args[0]);

        panic!("Wrong number of args");
    }

    let mode_str = args[1].clone().into_string().ok();
    let mode = match mode_str.as_ref().map(|string| string.as_str()) {
        Some("bytes") => Mode::Bytes,
        Some("chars") => Mode::Chars,
        Some("words") => Mode::Words,
        _ => {
            eprint_usage(&args[0]);

            panic!("Unrecognized mode");
        }
    };

    let file_conts = fs::read(&args[2])?;

    match mode {
        Mode::Bytes => {
            let suffix_tree = SuffixTree::construct(&file_conts).expect("Empty file");

            run_suffix_tree_tools(&file_conts, suffix_tree, |bytes| bytes, |str| u8::from_str_radix(str, 10).ok())?;
        }
        Mode::Chars => {
            let chars: Vec<char> = String::from_utf8(file_conts).unwrap_or_else(|err| {
                panic!("Couldn't convert file to UTF-8: {}", err);
            }).chars().collect();
            let suffix_tree = SuffixTree::construct(&chars).expect("Empty file");

            run_suffix_tree_tools(&chars, suffix_tree, |chars| String::from_iter(chars.iter()), |str| {
                let mut chars = str.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Some(c),
                    _ => None,
                }
            })?;
        }
        Mode::Words => {
            let string = String::from_utf8(file_conts).unwrap_or_else(|err| {
                panic!("Couldn't convert file to UTF-8: {}", err);
            });
            let words: Vec<&str> = string.trim().split_whitespace().collect();
            let suffix_tree = SuffixTree::construct(&words).expect("Empty file");

            run_suffix_tree_tools(&words, suffix_tree, |words| words.join(" "), |_| None)?;
        }
    }
    
    Ok(())
}