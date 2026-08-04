#[test]
fn test_assert_eq_type_tp_expr_ty() {
    let expr: i8 = 1;
    assert_eq_type!(expr, i8);
}

#[test]
fn test_assert_ne_type_tp_expr_ty() {
    let expr: i8 = 1;
    assert_ne_type!(expr, i16);
}

#[test]
fn test_is_same_tp_two_args() {
    assert!(is_same!(i8, i8));
}
