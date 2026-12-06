macro_rules! requires {
    ( $( $arg:tt )* ) => {
        debug_assert!( $( $arg )* );
    };
}

macro_rules! ensures {
    ( $( $arg:tt )* ) => {
        debug_assert!( $( $arg )* );
    };
}

macro_rules! debug_assert_consistent_with {
    ( $pst:expr, $text_prefix:expr ) => {
        #[cfg(debug_assertions)]
        $pst.assert_consistent_with($text_prefix);
    };
}

macro_rules! requires_consistent_with {
    ( $pst:expr, $text_prefix:expr ) => {
        #[cfg(debug_assertions)]
        $pst.assert_consistent_with($text_prefix);
    };
}

macro_rules! ensures_consistent_with {
    ( $pst:expr, $text_prefix:expr ) => {
        #[cfg(debug_assertions)]
        $pst.assert_consistent_with($text_prefix);
    };
}

pub(crate) use requires;
pub(crate) use ensures;
pub(crate) use debug_assert_consistent_with;
pub(crate) use requires_consistent_with;
pub(crate) use ensures_consistent_with;