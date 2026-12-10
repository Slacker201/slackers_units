use crate::unit;

#[test]
fn pp_correct_exponent() {
    let one_meter = unit!(1m ^ 1);
    let one_square_meter = unit!(1m ^ 2);
    let two_meters = unit!(2m);
    let two_square_meters = unit!(2m ^ 2);
    let meter_neg_1 = unit!(1m ^ -1);
    let two_meter_neg_1 = unit!(2m ^ -1);
    let meter_neg_2 = unit!(1m ^ -2);
    let two_meter_neg_2 = unit!(2m ^ -2);

    assert_eq!(format!("{one_meter:?}"), "1m");
    assert_eq!(format!("{one_square_meter:?}"), "1m^2");
    assert_eq!(format!("{two_meters:?}"), "2m");
    assert_eq!(format!("{two_square_meters:?}"), "2m^2");
    assert_eq!(format!("{meter_neg_1:?}"), "1/m");
    assert_eq!(format!("{two_meter_neg_1:?}"), "2/m");
    assert_eq!(format!("{meter_neg_2:?}"), "1/m^2");
    assert_eq!(format!("{two_meter_neg_2:?}"), "2/m^2");
}
