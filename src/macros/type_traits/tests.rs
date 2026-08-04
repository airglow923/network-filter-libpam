#[test]
fn test_is_same_tp_two_args() {
    assert!(is_same!(i8, i8));
}

#[test]
fn test_is_same_tp_three_args() {
    assert!(is_same!(i8, i8, i8));
}

#[test]
fn test_is_same_tp_four_args() {
    assert!(is_same!(i8, i8, i8, i8));
}

#[test]
fn test_is_same_tn_two_args() {
    assert!(!is_same!(i8, i16));
}

#[test]
fn test_is_same_tn_three_args1() {
    assert!(!is_same!(i8, i8, i16));
}

#[test]
fn test_is_same_tn_three_args2() {
    assert!(!is_same!(i8, i16, i8));
}
