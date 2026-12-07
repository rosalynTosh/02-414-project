macro_rules! requires {
    ( $( $arg:tt )* ) => {
        debug_assert!( $( $arg )* );
    };
}

macro_rules! requires_consistent_with {
    ( $pst:expr, $consistency_target:expr ) => {
        #[cfg(debug_assertions)]
        $pst.assert_consistent_with($consistency_target);
    };
}

macro_rules! ensures_consistent_with {
    ( $pst:expr, $consistency_target:expr ) => {
        #[cfg(debug_assertions)]
        $pst.assert_consistent_with($consistency_target);
    };
}

pub(crate) use requires;
pub(crate) use requires_consistent_with;
pub(crate) use ensures_consistent_with;