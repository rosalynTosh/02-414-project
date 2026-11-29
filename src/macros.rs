#[macro_export]
macro_rules! requires {
    ( $( $arg:tt )* ) => {
        debug_assert!( $( $arg )* );
    };
}

#[macro_export]
macro_rules! ensures {
    ( $( $arg:tt )* ) => {
        debug_assert!( $( $arg )* );
    };
}