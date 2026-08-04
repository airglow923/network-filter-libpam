#[allow(unused_macros)]
macro_rules! assert_eq_type {
    ($left:expr, $right:ty $(,)?) => {
        assert!(is_type_of!($left, $right));
    };
    ($left:expr, $right:expr $(,)?) => {
        assert!(is_type_of!($left, $right));
    };
}

#[allow(unused_macros)]
macro_rules! assert_ne_type {
    ($left:expr, $right:ty $(,)?) => {
        assert!(!is_type_of!($left, $right));
    };
    ($left:expr, $right:expr $(,)?) => {
        assert!(!is_type_of!($left, $right));
    };
}

#[cfg(test)]
mod tests;
