mod integer_repr;
pub use integer_repr::NumberRepr;
pub use integer_repr::RatioRepr;
use num_traits::ConstOne;
pub const NUMBER_REPR_ONE: NumberRepr = NumberRepr::ONE;
pub const RATIO_REPR_ONE: RatioRepr = RatioRepr::ONE;
