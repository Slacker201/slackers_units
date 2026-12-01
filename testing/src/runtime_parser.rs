#[test]
fn multiplies_implicit_multiplication_correctly() {
    assert_eq!(Ok(unit!(0.1m ^ 2)), crate::RuntimeParser::parse("0.1m^2"));
    assert_eq!(
        Ok(unit!((0.1m) ^ 2)),
        crate::RuntimeParser::parse("(0.1m)^2")
    );
}
