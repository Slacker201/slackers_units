use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::Ident;

use crate::data::validated_sys::ValidatedSystem;

macro_rules! gen_vec_change_op {
    ($operand_1: ident, $operand_2: ident, $result: ident, $pd_names: ident, $value_op: ident, $value_op_fn: ident, $value_op_sym: tt, $typenum_op: ident, ) => {
        quote! {
            impl<
                #(
                    #$operand_1: ::slackers_units::typenum::Integer + core::ops::$typenum_op<#$operand_2, Output = #$result>,
                    #$operand_2: ::slackers_units::typenum::Integer,
                    #$result: ::slackers_units::typenum::Integer,
                )*
                B: core::ops::$value_op<B, Output=B>,
            > core::ops::$value_op<Unit<
                #(#$operand_2,)*
                B,
            >> for Unit<
                #(#$operand_1,)*
                B,
            > {
                type Output = Unit<#(#$result,)* B,>;

                fn $value_op_fn(self, other: Unit<#(#$operand_2,)* B>) -> Self::Output {
                    Unit::<#(#$result,)* B,> {
                        #(
                            #$pd_names: core::marker::PhantomData,
                        )*
                        value: self.value $value_op_sym other.value,
                    }
                }
            }
        }
    };
}
macro_rules! gen_norm_op {
    ($constrained: ident, $ud_names: ident, $pd_names: ident, $value_op: ident, $value_op_fn: ident, $value_op_sym: tt) => {
        quote! {
            impl<
                #$constrained
                B: core::ops::$value_op<B, Output=B>,
            > core::ops::$value_op<Unit<
                #$ud_names
                B,
            >> for Unit<
                #$ud_names
                B,
            > {
                type Output = Unit<#$ud_names B,>;

                fn $value_op_fn(self, other: Unit<#$ud_names B>) -> Self::Output {
                    Unit::<#$ud_names B,> {
                        #(
                            #$pd_names: core::marker::PhantomData,
                        )*
                        value: self.value $value_op_sym other.value,
                    }
                }
            }
        }
    };
}

macro_rules! gen_assign_op {
    ($constrained: ident, $ud_names: ident, $op: ident, $func_name: ident, $sym: tt) => {
        quote! {
            impl<
                #$constrained
                B: core::ops::$op
            > core::ops::$op for Unit<#$ud_names B> {
                fn $func_name(&mut self, other: Self) {
                    self.value $sym other.value;
                }
            }
        }
    };
}

impl ValidatedSystem {
    pub fn generate_unit_definition(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_pd_names = &self.unit_generic_names;
        let pd_names = &self.unit_phantom_data_names;
        let default_backer = &self.default_backer.backer;
        quote! {
            #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
            pub(crate) struct Unit<
                #constrained
                B = #default_backer,
            > {
                #(
                    #pd_names: core::marker::PhantomData<#ud_pd_names>,
                )*
                value: B,
            }
        }
    }
    pub fn generate_unit_arithmatic_impl(&self) -> TokenStream {
        let (operand_1, operand_2, result) = &self.unit_arith_generic_names;
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);
        let pd_names = &self.unit_phantom_data_names;

        let mut ts = TokenStream::new();
        ts.extend(gen_vec_change_op!(
            operand_1,
            operand_2,
            result,
            pd_names,
            Mul,
            mul,
            *,
            Add,
        ));
        ts.extend(gen_vec_change_op!(
            operand_1,
            operand_2,
            result,
            pd_names,
            Div,
            div,
            /,
            Sub,
        ));
        ts.extend(gen_norm_op!(
            constrained,
            ud_names,
            pd_names,
            Add,
            add,
            +
        ));
        ts.extend(gen_norm_op!(
            constrained,
            ud_names,
            pd_names,
            Sub,
            sub,
            -
        ));
        ts.extend(gen_assign_op!(
            constrained,
            ud_names,
            AddAssign,
            add_assign,
            +=
        ));
        ts.extend(gen_assign_op!(
            constrained,
            ud_names,
            SubAssign,
            sub_assign,
            -=
        ));
        ts
    }

    pub fn generate_new(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);
        let pd_names = &self.unit_phantom_data_names;

        quote! {
            impl<
            #constrained
            B> Unit<#ud_names B> {
                pub fn new(value: B) -> Self {
                    Self {
                        #(
                            #pd_names: core::marker::PhantomData,
                        )*
                        value,
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_lines)]
    pub fn generate_unit_debug(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let len = constrained.0.len();
        let ud_names = UnitVector::<false>(&self.unit_generic_names);
        let get_prefix = if self.runtime_prefix_data.is_empty() {
            quote! {""}
        } else {
            quote! {
                if value < ::slackers_units::traits::Conversion::convert(NINENINENIE)
                        && value
                            >= ::slackers_units::traits::Conversion::convert(
                                ::slackers_units::data::RATIO_REPR_ONE,
                            ) {
                        ""
                    } else {
                        match &first_unit {
                            None => "",
                            Some((unit, Op::Mul, pow)) => {
                                let mut prefixes = Prefix::get_all().clone();
                                prefixes.sort_by_key(|prefix| prefix.get_multiplier());
                                let mut shortest_prefix = None;
                                for prefix in prefixes {
                                    if !prefix.should_print() {
                                        continue;
                                    }
                                    if unit.get_map().contains(prefix.get_map()) {
                                        let v = value.clone()
                                            * <B as ::slackers_units::traits::Conversion>::convert(pow_number(prefix.get_multiplier().recip(), *pow));
                                        let check =
                                            v < ::slackers_units::traits::Conversion::convert(NINENINENIE);

                                        if check {
                                            let check_2 = v
                                                > ::slackers_units::traits::Conversion::convert(
                                                    ZEROPOINTONE,
                                                );
                                            if shortest_prefix.is_none() || check_2 {
                                                shortest_prefix = Some(prefix);
                                            }
                                        }
                                    }
                                }
                                if let Some(prefix) = shortest_prefix {
                                    value = value
                                            * <B as ::slackers_units::traits::Conversion>::convert(pow_number(prefix.get_multiplier().recip(), *pow));
                                    prefix.get_shortest_alias()
                                } else {
                                    ""
                                }
                            }
                            Some((unit, Op::Div, pow)) => {
                                let mut prefixes = Prefix::get_all().clone();
                                prefixes.sort_by_key(|prefix| prefix.get_multiplier());
                                let mut shortest_prefix = None;
                                for prefix in prefixes {
                                    if !prefix.should_print() {
                                        continue;
                                    }
                                    if unit.get_map().contains(prefix.get_map()) {
                                        let v = value.clone()
                                            * <B as ::slackers_units::traits::Conversion>::convert(pow_number(prefix.get_multiplier(), *pow));
                                        let check =
                                            v < ::slackers_units::traits::Conversion::convert(NINENINENIE);

                                        if check {
                                            let check_2 = v
                                                > ::slackers_units::traits::Conversion::convert(
                                                    ZEROPOINTONE,
                                                );
                                            if shortest_prefix.is_none() || check_2 {
                                                shortest_prefix = Some(prefix);
                                            }
                                        }
                                    }
                                }
                                if let Some(prefix) = shortest_prefix {
                                    value = value
                                            * <B as ::slackers_units::traits::Conversion>::convert(pow_number(prefix.get_multiplier(), *pow));
                                    prefix.get_shortest_alias()
                                } else {
                                    ""
                                }
                            }
                        }
                    }
            }
        };
        quote! {
            impl<
                #constrained
                B: ::slackers_units::traits::Conversion
                    + Clone
                    + core::ops::Mul<Output = B>
                    + core::cmp::PartialOrd,
            > core::fmt::Debug
                for Unit<
                    #ud_names
                    B,
                >
            {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    let (value, true_str) = to_pretty(&<Self as UnitTrait>::get_vector(), self.value.clone(), true);
                    write!(
                        f,
                        "{}{}",
                        ::slackers_units::traits::Conversion::to_serialized(&value),
                        true_str
                    )
                }
            }

            fn to_pretty<B>(self_vector: &[i32; #len], self_value: B, accept_prefix: bool) -> (B, String)
                where B: ::slackers_units::traits::Conversion
                    + Clone
                    + core::ops::Mul<Output = B>
                    + core::cmp::PartialOrd
                {
                let units = UnitType::get_all();
                let mut solver = Solver {
                    target: self_vector,
                    units,
                    current_vec: [0; #len],
                    best_score: u32::MAX,
                    current_units: [core::mem::MaybeUninit::uninit(); 128],
                    current_unit_len: 0,
                };
                solver.find_and_apply_best_fit();
                let units =
                    unsafe { solver.current_units[0..solver.current_unit_len].assume_init_ref() }.to_vec();
                let mut new_units = Vec::new();
                for (op, unit) in units {
                    match op {
                        Op::Mul => {
                            if let Some((_, pow, _)) =
                                new_units.iter_mut().find(|(_, _, sunit)| *sunit == unit)
                            {
                                *pow += 1;
                            } else {
                                new_units.push((op, 1, unit));
                            }
                        }
                        Op::Div => {
                            if let Some((_, pow, _)) =
                                new_units.iter_mut().find(|(_, _, sunit)| *sunit == unit)
                            {
                                *pow -= 1;
                            } else {
                                new_units.push((op, -1, unit));
                            }
                        }
                    }
                }
                let mut multiplier = ::slackers_units::data::RATIO_REPR_ONE;
                let mut mul = String::new();
                let mut div = String::new();
                let mut div_count = 0;
                let mut mul_count = 0;
                let mut first_unit = None;
                for (op, pow, unit) in &new_units {
                    match op {
                        Op::Mul => {
                            mul_count += 1;
                            if !mul.is_empty() {
                                mul.push('*');
                            }
                            if first_unit.is_none() {
                                first_unit = Some((*unit, Op::Mul, *pow));
                            }
                            mul.push_str(unit.get_shortest_alias());
                            let true_mult = pow_number(unit.get_multiplier(), *pow);
                            multiplier /= true_mult;
                            if *pow != 1 {
                                mul.push_str(&format!("^{}", pow));
                            }
                        }
                        Op::Div => {
                            div_count += 1;
                            if !div.is_empty() {
                                div.push('*');
                            }
                            if first_unit.is_none() {
                                first_unit = Some((*unit, Op::Div, *pow));
                            }
                            div.push_str(unit.get_shortest_alias());
                            let true_mult =
                                pow_number(unit.get_multiplier(), *pow);

                            multiplier *= true_mult;
                            if i32::abs(*pow) != 1 {
                                div.push_str(&format!("^{}", i32::abs(*pow)));
                            }
                        }
                    }
                }
                let mut value = self_value.clone();
                value = value * <B as ::slackers_units::traits::Conversion>::convert(multiplier);

                const NINENINENIE: ::slackers_units::data::RatioRepr =
                    ::slackers_units::data::RatioRepr::new_raw(
                        const {
                            if let Ok(v) = ::slackers_units::data::NumberRepr::from_str_radix("999", 10) {
                                v
                            } else {
                                panic!("Overflow")
                            }
                        },
                        const {
                            if let Ok(v) = ::slackers_units::data::NumberRepr::from_str_radix("1", 10) {
                                v
                            } else {
                                panic!("Overflow")
                            }
                        },
                    );
                const ZEROPOINTONE: ::slackers_units::data::RatioRepr =
                    ::slackers_units::data::RatioRepr::new_raw(
                        const {
                            if let Ok(v) = ::slackers_units::data::NumberRepr::from_str_radix("1", 10) {
                                v
                            } else {
                                panic!("Overflow")
                            }
                        },
                        const {
                            if let Ok(v) = ::slackers_units::data::NumberRepr::from_str_radix("1", 10) {
                                v
                            } else {
                                panic!("Overflow")
                            }
                        },
                    );

                let prefix = if accept_prefix {
                    #get_prefix
                } else {
                    ""
                };
                let true_str = match (mul.is_empty(), div.is_empty()) {
                    (true, true) => "".to_string(),
                    (true, false) => {
                        if first_unit.map(|(_, op, _)| op == Op::Div).unwrap_or(false) {
                            format!("/{}{}", prefix, div)
                        } else {
                            format!("/{}", div)
                        }
                    }
                    (false, true) => {
                        if first_unit.map(|(_, op, _)| op == Op::Mul).unwrap_or(false) {
                            format!("{}{}", prefix, mul)
                        } else {
                            format!("/{}", mul)
                        }
                    }
                    (false, false) => {
                        let mul = if mul_count == 1 {
                            format!("{prefix}{}", mul)
                        } else {
                            format!("({prefix}{})", mul)
                        };
                        let div = if div_count == 1 {
                            format!("{}", div)
                        } else {
                            format!("({})", div)
                        };
                        format!("{0}/{1}", mul, div)
                    }
                };

                (value, true_str)
            }
        }
    }
    pub fn generate_extra_helper_functions(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);

        quote! {
            impl<
            #constrained
            B: ::slackers_units::traits::Min> Unit<#ud_names B> {
                pub fn min<'a>(&'a self, other: &'a Self) -> &'a Self {
                    if ::slackers_units::traits::Min::is_min(&self.value, &other.value) {
                        self
                    } else {
                        other
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_lines)]
    pub fn generate_debug_solver(&self) -> TokenStream {
        let len = self.unit_generic_names.len();
        quote! {
            #[derive(Debug)]
            struct Solver<'a> {
                target: &'a [i32; #len],
                units: &'a [UnitType],
                current_vec: [i32; #len],
                best_score: u32,
                current_units: [core::mem::MaybeUninit<(Op, UnitType)>; 128],
                current_unit_len: usize,
            }

            impl<'a> Solver<'a> {
                fn find_best_fit(&self) -> Option<(u32, Op, usize)> {
                    let mut best_score = self.best_score;
                    let mut best_idx = usize::MAX;
                    let mut best_op = Op::Mul;
                    for (idx, unit) in self.units.iter().enumerate() {
                        for op in [Op::Mul, Op::Div] {
                            let (dim_count, score) = self.evaluate(op, unit);
                            let true_score = dim_count + score * 2;
                            let is_lower = true_score < best_score;
                            best_score = if is_lower { true_score } else { best_score };
                            best_idx = if is_lower { idx } else { best_idx };
                            best_op = if is_lower { op } else { best_op };
                        }
                    }

                    if best_idx != usize::MAX {
                        Some((best_score, best_op, best_idx))
                    } else {
                        None
                    }
                }

                fn evaluate(&self, op: Op, unit: &UnitType) -> (u32, u32) {
                    let other_vec = unit.get_vector();
                    let mut deviation = 0;
                    match op {
                        Op::Mul => {
                            for ((s_dim, other_dim), target_dim) in
                                self.current_vec.iter().zip(other_vec).zip(self.target)
                            {
                                deviation += target_dim.abs_diff(*s_dim + other_dim);
                            }
                        }
                        Op::Div => {
                            for ((s_dim, other_dim), target_dim) in
                                self.current_vec.iter().zip(other_vec).zip(self.target)
                            {
                                deviation += target_dim.abs_diff(*s_dim - other_dim);
                            }
                        }
                    }
                    (
                        other_vec.into_iter().fold(0, |fold, b| fold + b.abs()) as u32,
                        deviation,
                    )
                }
                fn apply_unit(&mut self, op: Op, unit: UnitType) {
                    if self.current_unit_len >= 128 {
                        panic!("Unit vector exceeded buffer")
                    }
                    self.current_units[self.current_unit_len] = core::mem::MaybeUninit::new((op, unit));
                    self.current_unit_len += 1;
                }
                fn rebuild_current_vector(&mut self) {
                    let mut new_vector = [0; #len];
                    for unit in &self.current_units[0..self.current_unit_len] {
                        let (op, unit) = unsafe { unit.assume_init() };

                        match op {
                            Op::Mul => new_vector
                                .iter_mut()
                                .zip(unit.get_vector())
                                .for_each(|(a, b)| *a += b),
                            Op::Div => new_vector
                                .iter_mut()
                                .zip(unit.get_vector())
                                .for_each(|(a, b)| *a -= b),
                        }
                    }
                    self.current_vec = new_vector;
                }
                fn find_and_apply_best_fit(&mut self) -> Option<()> {
                    while let Some((best_score, op, idx)) = self.find_best_fit() {
                        self.best_score = best_score;
                        let unit = self.units[idx];
                        self.apply_unit(op, unit);
                        self.rebuild_current_vector();
                        if self.current_vec == *self.target {
                            break;
                        }
                    }
                    Some(())
                }
            }
            fn pow_number(number: ::slackers_units::data::RatioRepr, pow: i32) -> ::slackers_units::data::RatioRepr {
                let mut one = ::slackers_units::data::RATIO_REPR_ONE;
                let true_pow = if pow.is_negative() {
                    number.recip()
                } else {
                    number
                };
                for _ in 0..pow.abs() {
                    one *= true_pow
                }
                one
            }
        }
    }

    pub fn generate_unit_trait(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);
        let individual_names = &self.unit_generic_names;
        let len = self
            .unit_context
            .unit_id_to_vector
            .values()
            .next()
            .unwrap()
            .1
            .len();
        quote! {
            pub trait __inner_unit_trait__ {
                type __Inner_Input__: ::slackers_units::traits::Conversion;
                fn __inner_get_vector__() -> [i32; #len];
                fn __inner_new__(value: Self::__Inner_Input__) -> Self;
            }

            pub trait UnitTrait: __inner_unit_trait__ {
                type Input: ::slackers_units::traits::Conversion;
                fn get_vector() -> [i32; #len];
                fn trait_new(value: Self::Input) -> Self;
            }

            impl<#constrained B: ::slackers_units::traits::Conversion> __inner_unit_trait__ for Unit<#ud_names B> {
                type __Inner_Input__ = B;
                fn __inner_get_vector__() -> [i32; #len] {
                    [
                        #(
                            #individual_names::to_i32(),
                        )*
                    ]
                }
                fn __inner_new__(value: Self::__Inner_Input__) -> Self {
                    Self::new(value)
                }
            }
            impl<T: __inner_unit_trait__> UnitTrait for T {
                type Input = T::__Inner_Input__;
                fn get_vector() -> [i32; #len] {
                    T::__inner_get_vector__()
                }
                fn trait_new(value: Self::Input) -> Self {
                    T::__inner_new__(value)
                }
            }
        }
    }

    #[cfg(feature = "serde")]
    pub fn generate_serde(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);
        quote! {
            impl<
                #constrained
                B: ::core::fmt::Debug + ::slackers_units::traits::Conversion + Clone + ::core::ops::Mul<Output = B> + core::cmp::PartialOrd,
            > ::slackers_units::serde::Serialize for Unit<
                #ud_names
                B,
            > {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
            S: ::slackers_units::serde::Serializer {
                let s = format!("{self:?}");

                serializer.serialize_str(&s)
            }
        }

        impl<'de,
                #constrained
                B: ::slackers_units::traits::Conversion,
            > ::slackers_units::serde::Deserialize<'de> for Unit<
                #ud_names
                B,
            > {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::slackers_units::serde::Deserializer<'de> {
                    deserializer.deserialize_str(UnitVisitor::<Self>::default())
                }
            }

        struct UnitVisitor<U: UnitTrait>(core::marker::PhantomData<U>);

        impl<U: UnitTrait> Default for UnitVisitor<U> {
            fn default() -> Self {
                Self(Default::default())
            }
        }

        impl<U: UnitTrait> ::slackers_units::serde::de::Visitor<'_> for UnitVisitor<U> {
            type Value = U;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                writeln!(formatter, "a valid unit")
            }

            fn visit_borrowed_str<E>(self, v: &'_ str) -> Result<Self::Value, E>
                where
                    E: core::error::Error + ::slackers_units::serde::de::Error,
                {
                    RuntimeParser::parse(v).map_err(|e| ::slackers_units::serde::de::Error::custom(e))
                }
            }
        }
    }

    pub fn generate_parse_error_printers(&self) -> TokenStream {
        quote! {
            impl<'a> core::fmt::Display for ParseError<'a> {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    match self {
                        ParseError::ParseIntFailure(parse_int_error) => {
                            write!(f, "Failed to parse a bnum integer: {parse_int_error}")
                        },
                        ParseError::I32ParseIntError(parse_int_error) => {
                            write!(f, "Failed to parse a 32 bit integer: {parse_int_error}")
                        },
                        ParseError::TrailingBytes(items) => {
                            match str::from_utf8(items) {
                                Ok(s) => write!(f, "Found trailing characters: `{s}`"),
                                Err(_) => write!(f, "Found trailing bytes: {items:?}"),
                            }
                        },
                        ParseError::UnknownUnit(items) => {
                            match str::from_utf8(items) {
                                Ok(s) => write!(f, "Unknown unit: `{s}`"),
                                Err(_) => write!(f, "Unknown Unit: {items:?}"),
                            }
                        },
                        ParseError::UnsupportedPrefix(prefix, unit_type) => {
                            write!(f, "`{prefix:?}` does not support unit `{unit_type:?}`")
                        },
                        ParseError::MismatchedUnitVector { expected, got } => {
                            let (_, expected) = to_pretty(expected, <f64 as ::slackers_units::traits::Conversion>::convert(::slackers_units::data::RATIO_REPR_ONE), false);
                            let (_, got) = to_pretty(got, <f64 as ::slackers_units::traits::Conversion>::convert(::slackers_units::data::RATIO_REPR_ONE), false);
                            write!(f, "Expected `{expected}`, got `{got}`")
                        },
                        ParseError::ExpectedValue => {
                            write!(f, "Expected number or identifier")
                        },
                        ParseError::ExpectedClosingParen => {
                            write!(f, "Expected `)`")
                        },
                        ParseError::ExpectedExponent => {
                            write!(f, "Expected exponent")
                        }
                        ParseError::ExpectedNumberSomewhere => {
                            write!(f, "Expected number somewhere")
                        }
                        ParseError::ScientificExponentOverflow(overflow_amount) => {
                            write!(f, "10^{overflow_amount} be wide like yo mama")
                        }
                    }
                }
            }


            impl<'a> core::fmt::Debug for ParseError<'a> {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    core::fmt::Display::fmt(self, f)
                }
            }
        }
    }
}

pub struct UnitVector<'a, const SHOULD_CONSTRAIN: bool>(pub &'a [Ident]);

impl<const SHOULD_CONSTRAIN: bool> ToTokens for UnitVector<'_, SHOULD_CONSTRAIN> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let data = &self.0;
        if SHOULD_CONSTRAIN {
            tokens.extend(quote! {
                #(
                    #data: ::slackers_units::Integer,
                )*
            });
        } else {
            tokens.extend(quote! {
                #(
                    #data,
                )*
            });
        }
    }
}
