mod suffix_tree;
mod partial_suffix_tree;
mod construct;
mod matcher;

pub use suffix_tree::{STChild, SuffixTree};
pub use construct::construct_suffix_tree;
pub use matcher::{SuffixTreeMatcher, SuffixTreeIndexIterator};