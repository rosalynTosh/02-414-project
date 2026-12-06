/// Preprocesses a pattern in some way, providing a function which finds exact matches of that pattern in a text and returns an iterator over the indices it appears at.
pub trait PatternMatcher<'p, T: 'p>: Sized {
    type IndexIterator<'i, 't>: Iterator<Item = usize> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<Self>;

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