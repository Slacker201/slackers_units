use bnum::Integer;
use num_rational::Ratio;
pub type RatioRepr = Ratio<NumberRepr>;

cfg_select! {
    feature = "converter_256" => {
        pub type NumberRepr = Integer<true, 256, 0, 0>;
    }
    feature = "converter_128" => {
        pub type NumberRepr = Integer<true, 128, 0, 0>;
    }
    feature = "converter_64" => {
        pub type NumberRepr = Integer<true, 64, 0, 0>;
    }
    feature = "converter_32" => {
        pub type NumberRepr = Integer<true, 32, 0, 0>;
    }
    feature = "converter_16" => {
        pub type NumberRepr = Integer<true, 16, 0, 0>;
    }
    feature = "converter_8" => {
        pub type NumberRepr = Integer<true, 8, 0, 0>;
    }
    feature = "converter_4" => {
        pub type NumberRepr = Integer<true, 4, 0, 0>;
    }
    feature = "converter_2" => {
        pub type NumberRepr = Integer<true, 2, 0, 0>;
    }
    feature = "converter_1" => {
        pub type NumberRepr = Integer<true, 1, 0, 0>;
    }
    _ => {
        pub type NumberRepr = Integer<true, 8, 0, 0>;
    }
}
