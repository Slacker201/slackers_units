#[test]
fn multiplies_implicit_multiplication_correctly() {
    assert_eq!(Ok(unit!(0.1m ^ 2)), crate::RuntimeParser::parse("0.1m^2"));
    assert_eq!(
        Ok(unit!((0.1m) ^ 2)),
        crate::RuntimeParser::parse("(0.1m)^2")
    );
}

#[test]
fn runtime_parser_round_trip() {
    let value = unit!(1m);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(2m);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(1m ^ 2);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(2m ^ 2);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(1m ^ -1);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(2m ^ -1);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(1m ^ -2);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );

    let value = unit!(2m ^ -2);
    assert_eq!(
        Ok(value),
        crate::RuntimeParser::parse(&format!("{value:?}"))
    );
}
