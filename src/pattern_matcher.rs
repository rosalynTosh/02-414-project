/// Preprocesses a pattern in some way, providing a function which finds exact matches of that pattern in a text and returns an iterator over the indices it appears at.
pub trait PatternMatcher<'p, T: 'p>: Sized {
    /// An iterator over match indices returned by the matcher.
    /// 
    /// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the
    /// index of the first character in the match, if the pattern is a non-empty string).
    type IndexIterator<'i, 't>: Iterator<Item = usize> where Self: 'i, T: 't;

    /// Instantiates a matcher from a pattern.
    /// 
    /// May return `None` under any circumstances, such as if the length of the pattern is incompatible with the
    /// algorithm the exact matching implementation uses.
    fn from_pattern(pattern: &'p [T]) -> Option<Self>;

    /// Given a text, returns an iterator over the indices at which the matcher's pattern appears in the text.
    /// 
    /// The indices are [`usize`]s representing the number of characters preceding the match, or equivalently, the index
    /// of the first character in the match, if the pattern is a non-empty string). If the pattern is the empty string,
    /// the matcher must return every index from 0 to the length of the text, inclusive.
    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't>;
}

#[cfg(test)]
#[macro_export]
macro_rules! assert_pattern_matcher_case {
    ( $Matcher:ident, $pattern_str:expr, $text_str:expr, $indices:expr ) => {
        {
            let pattern = $pattern_str.chars().collect::<Vec<_>>();
            let text = $text_str.chars().collect::<Vec<_>>();

            match $Matcher::from_pattern(&pattern) {
                Some(matcher) => {
                    let mut matcher_indices: Vec<_> = matcher.find_indices_in(&text).collect();
                    matcher_indices.sort_unstable();
                    itertools::assert_equal(matcher_indices, $indices.iter().copied());
                }
                None => {}
            }
        }
    }
}

/// Inserts a module called `tests` containing unit tests for a type implementing [`PatternMatcher`].
/// 
/// The implementation of [`PatternMatcher`] must be passed to the macro as an identifier.
#[macro_export]
macro_rules! pattern_matcher_unit_tests {
    ( $Matcher:ident ) => {
        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::assert_pattern_matcher_case as assert_matcher_case;
            use crate::matcher_unit_tests::matcher_unit_tests;

            matcher_unit_tests!($Matcher);
        }
    }
}