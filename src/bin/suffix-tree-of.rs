use std::io;

use project_02_414::text_matchers::suffix_tree::construct_suffix_tree;

fn main() -> io::Result<()> {
    println!("Construct suffix tree of (single-line) string:");

    let mut input = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut input)?;

    let input_chars = input.chars().collect::<Vec<_>>();

    let suffix_tree = construct_suffix_tree(&input_chars[..(&input_chars.len() - 1)]);

    println!("\nSuffix Tree:");
    dbg!(suffix_tree);

    Ok(())
}