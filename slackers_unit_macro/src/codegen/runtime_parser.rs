use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};

use crate::{
    codegen::unit_definition::UnitVector, compile_parser_impl::parsed_unit::DecimalWrapper,
    data::validated_sys::ValidatedSystem,
};

impl ValidatedSystem {
    pub(crate) fn generate_unit_enum(&self) -> TokenStream {
        let prefix_class_count = self.prefix_class_count.div_ceil(8);
        let dim_count = self.runtime_unit_data[0].vector.len();
        let names: Box<[_]> = self
            .runtime_unit_data
            .iter()
            .map(|runtime| format_ident!("{}", runtime.name))
            .collect();
        let name_count = names.len();
        let shortest_alias = self
            .runtime_unit_data
            .iter()
            .map(|runtime| &runtime.shortest_alias);
        let vectors: Box<[_]> = self
            .runtime_unit_data
            .iter()
            .map(|runtime| Vector(&runtime.vector))
            .collect();
        let maps = self
            .runtime_unit_data
            .iter()
            .map(|runtime| &runtime.grouping_bitmap);
        let multipliers = self
            .runtime_unit_data
            .iter()
            .map(|runtime| DecimalWrapper(runtime.multiplier));
        let integer_repr = DecimalWrapper::get_integer();

        quote! {
            #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
            pub enum UnitType {
                #(#names,)*
            }

            impl UnitType {
                pub fn get_vector(&self) -> [i32; #dim_count] {
                    match self {
                        #(
                            Self::#names => #vectors,
                        )*
                    }
                }

                pub fn get_map(&self) -> &'static ::slackers_units::slk_bitmap::Bitmap<#prefix_class_count> {
                    match self {
                        #(
                            Self::#names => &#maps,
                        )*
                    }
                }
                pub fn get_multiplier(&self) -> ::slackers_units::Ratio<#integer_repr> {
                    match self {
                        #(
                            Self::#names => #multipliers
                        )*
                    }
                }
                pub const fn get_all() -> &'static [Self; #name_count] {
                    &[
                        #(
                            Self::#names,
                        )*
                    ]
                }
                pub const fn get_shortest_alias(&self) -> &'static str {
                    match self {
                        #(
                            Self::#names => &#shortest_alias,
                        )*
                    }
                }
            }
        }
    }

    pub fn generate_prefix_enum(&self) -> TokenStream {
        let names: Box<[_]> = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| &runtime.name)
            .collect();
        let shortest_alias = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| &runtime.shortest_alias);
        let name_count = names.len();
        let len = self.prefix_class_count.div_ceil(8);
        let maps = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| &runtime.grouping_bitmap);
        let multiplier = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| DecimalWrapper(runtime.multiplier));
        let should_print = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| runtime.should_print);
        let integer_repr = DecimalWrapper::get_integer();
        let prefix_impls = if names.is_empty() {
            quote! {
                impl Prefix {
                    pub fn get_map(&self) -> &'static ::slackers_units::slk_bitmap::Bitmap<#len> {
                        const FULL_MAP: ::slackers_units::slk_bitmap::Bitmap<#len> = ::slackers_units::slk_bitmap::Bitmap::new([255; #len]);
                        &FULL_MAP
                    }
                    pub fn get_multiplier(&self) -> ::slackers_units::Ratio<#integer_repr> {
                        ::slackers_units::Ratio::ONE
                    }
                    pub fn should_print(&self) -> bool {
                        false
                    }
                }
            }
        } else {
            quote! {
                impl Prefix {
                    pub fn get_map(&self) -> &'static ::slackers_units::slk_bitmap::Bitmap<#len> {
                        match self {
                            #(
                                Self::#names => &#maps,
                            )*
                        }
                    }
                    pub fn get_multiplier(&self) -> ::slackers_units::Ratio<#integer_repr> {
                        match self {
                            #(
                                Self::#names => #multiplier,
                            )*
                        }
                    }
                    pub const fn get_all() -> &'static [Self; #name_count] {
                        &[
                            #(
                                Self::#names,
                            )*
                        ]
                    }
                    pub const fn get_shortest_alias(&self) -> &'static str {
                        match self {
                            #(
                                Self::#names => &#shortest_alias,
                            )*
                        }
                    }
                    pub fn should_print(&self) -> bool {
                        match self {
                            #(
                                Self::#names => #should_print,
                            )*
                        }
                    }
                }
            }
        };
        quote! {
            #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
            pub enum Prefix {
                #(
                    #names,
                )*
            }
            #prefix_impls
        }
    }

    pub fn generate_unit_parse_trie(&self) -> TokenStream {
        let unit_trie = &self.unit_context.unit_trie;
        let trie_tokens = unit_trie.to_tokens(&self.unit_id_to_name, &format_ident!("UnitType"));
        quote! {
            pub(crate)const __UNIT_TRIE__: ::slackers_units::parser::TrieNode<UnitType> = #trie_tokens;
        }
    }
    pub fn generate_prefix_parse_trie(&self) -> TokenStream {
        let unit_trie = &self.unit_context.prefix_trie;
        let trie_tokens = unit_trie.to_tokens(&self.prefix_id_to_name, &format_ident!("Prefix"));
        quote! {
            pub(crate)const __PREFIX_TRIE__: ::slackers_units::parser::TrieNode<Prefix> = #trie_tokens;
        }
    }
    #[allow(clippy::too_many_lines)]
    pub fn generate_parser(&self) -> TokenStream {
        let len = self.runtime_unit_data[0].vector.len();
        quote! {
            pub struct RuntimeParser;
            #[derive(PartialEq, Clone)]
            pub enum ParseError<'a> {
                ParseIntFailure(::slackers_units::ParseIntError),
                I32ParseIntError(core::num::ParseIntError),
                TrailingBytes(&'a [u8]),
                UnknownUnit(&'a [u8]),
                UnsupportedPrefix(Prefix, UnitType),
                MismatchedUnitVector { expected: [i32; #len], got: [i32; #len] },
                ExpectedValue,
                ExpectedExponent,
                ExpectedClosingParen,
                ExpectedNumberSomewhere,
                ScientificExponentOverflow(i32),
            }
            #[derive(PartialEq, Clone)]
            pub enum ParseErrorOwned {
                ParseIntFailure(::slackers_units::ParseIntError),
                I32ParseIntError(core::num::ParseIntError),
                TrailingBytes(Box<[u8]>),
                UnknownUnit(Box<[u8]>),
                UnsupportedPrefix(Prefix, UnitType),
                MismatchedUnitVector { expected: [i32; #len], got: [i32; #len] },
                ExpectedValue,
                ExpectedExponent,
                ExpectedClosingParen,
                ExpectedNumberSomewhere,
                ScientificExponentOverflow(i32),
            }

            impl<'a> From<ParseError<'a>> for ParseErrorOwned {
                fn from(value: ParseError<'a>) -> Self {
                    match value {
                        ParseError::ParseIntFailure(parse_int_error) => Self::ParseIntFailure(parse_int_error),
                        ParseError::I32ParseIntError(parse_int_error) => Self::I32ParseIntError(parse_int_error),
                        ParseError::TrailingBytes(items) => Self::TrailingBytes(Box::from(items)),
                        ParseError::UnknownUnit(items) => Self::UnknownUnit(Box::from(items)),
                        ParseError::UnsupportedPrefix(prefix, unit_type) => Self::UnsupportedPrefix(prefix, unit_type),
                        ParseError::MismatchedUnitVector { expected, got } => Self::MismatchedUnitVector {
                            expected,
                            got,
                        },
                        ParseError::ExpectedValue => Self::ExpectedValue,
                        ParseError::ExpectedExponent => Self::ExpectedExponent,
                        ParseError::ExpectedClosingParen => Self::ExpectedClosingParen,
                        ParseError::ExpectedNumberSomewhere => Self::ExpectedNumberSomewhere,
                        ParseError::ScientificExponentOverflow(exponent) => Self::ScientificExponentOverflow(exponent),
                    }
                }
            }
            impl<'a> From<&'a ParseErrorOwned> for ParseError<'a> {
                fn from(value: &'a ParseErrorOwned) -> Self {
                    match value {
                        ParseErrorOwned::ParseIntFailure(parse_int_error) => Self::ParseIntFailure(parse_int_error.clone()),
                        ParseErrorOwned::I32ParseIntError(parse_int_error) => Self::I32ParseIntError(parse_int_error.clone()),
                        ParseErrorOwned::TrailingBytes(items) => Self::TrailingBytes(items),
                        ParseErrorOwned::UnknownUnit(items) => Self::UnknownUnit(items),
                        ParseErrorOwned::UnsupportedPrefix(prefix, unit_type) => Self::UnsupportedPrefix(*prefix, *unit_type),
                        ParseErrorOwned::MismatchedUnitVector { expected, got } => Self::MismatchedUnitVector {
                            expected: *expected,
                            got: *got,
                        },
                        ParseErrorOwned::ExpectedValue => Self::ExpectedValue,
                        ParseErrorOwned::ExpectedExponent => Self::ExpectedExponent,
                        ParseErrorOwned::ExpectedClosingParen => Self::ExpectedClosingParen,
                        ParseErrorOwned::ExpectedNumberSomewhere => Self::ExpectedNumberSomewhere,
                        ParseErrorOwned::ScientificExponentOverflow(exponent) => Self::ScientificExponentOverflow(*exponent),
                    }
                }
            }
            impl<'a> core::error::Error for ParseError<'a> {}
            impl core::error::Error for ParseErrorOwned {}
            impl core::fmt::Debug for ParseErrorOwned {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    ParseError::from(self).fmt(f)
                }
            }
            impl core::fmt::Display for ParseErrorOwned {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    ParseError::from(self).fmt(f)
                }
            }
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            enum Op {
                Mul,
                Div,
            }

            #[derive(Debug)]
            struct ExprPiece {
                number_mult: ::slackers_units::data::RatioRepr,
                other_multiplier: ::slackers_units::data::RatioRepr,
                uv: [i32; #len],
            }

            impl RuntimeParser {
                pub fn parse<'a, U: UnitTrait>(data: &'a str) -> Result<U, ParseError<'a>> {
                    let expected = U::get_vector();
                    let expr_piece = Self::parse_full_expression(data)?;
                    let found_uv = expr_piece.uv;
                    let multiplier = expr_piece.number_mult * expr_piece.other_multiplier;

                    if expected != found_uv {
                        return Err(ParseError::MismatchedUnitVector {
                            expected,
                            got: found_uv,
                        });
                    }

                    Ok(U::trait_new(
                        ::slackers_units::traits::Conversion::convert(multiplier),
                    ))
                }

                const fn trim_end_matches<'s, 'm>(starter_str: &'s str, matcher: &'m str) -> &'s str {
                    if matcher.is_empty() {
                        return starter_str;
                    }
                    let true_starter_str = starter_str.as_bytes();
                    let true_matcher = matcher.as_bytes();
                    let matcher_len = true_matcher.len();

                    let mut current_str = true_starter_str;
                    'outer: loop {
                        let current_str_len = current_str.len();
                        if current_str_len < matcher_len {
                            break;
                        }
                        let split_idx = current_str_len - matcher_len;
                        let (truncated_str, end_slice) = current_str.split_at(split_idx);
                        let mut idx = 0;
                        'inner: loop {
                            if idx >= matcher_len {
                                current_str = truncated_str;
                                break 'inner;
                            }
                            if end_slice[idx] != true_matcher[idx] {
                                break 'outer;
                            }
                            idx += 1;
                        }
                    }
                    // Safe due to &str invariants
                    unsafe { str::from_utf8_unchecked(current_str) }
                }

                fn parse_ident<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                ) -> Result<(Option<Prefix>, Option<UnitType>), ParseError<'a>> {
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());

                    let ident_slice = ::slackers_units::slk_tokenstream::consume_while!(
                        ts,
                        token,
                        token.is_ascii_alphabetic() || *token == b'_'
                    );

                    if ident_slice.is_empty() {
                        return Err(ParseError::ExpectedValue);
                    }

                    if let Some((prefix, prefix_remainder)) = __PREFIX_TRIE__.parse(ident_slice)
                        && let Some((unit, unit_remainder)) = __UNIT_TRIE__.parse(prefix_remainder)
                    {
                        if unit_remainder.is_empty() {
                            if unit.get_map().contains(prefix.get_map()) {
                                return Ok((Some(*prefix), Some(*unit)));
                            } else {
                                return Err(ParseError::UnsupportedPrefix(*prefix, *unit));
                            }
                        } else {
                            return Err(ParseError::TrailingBytes(unit_remainder));
                        }
                    }
                    if let Some((unit, unit_remainder)) = __UNIT_TRIE__.parse(ident_slice) {
                        if unit_remainder.is_empty() {
                            return Ok((None, Some(*unit)));
                        } else {
                            return Err(ParseError::TrailingBytes(unit_remainder));
                        }
                    }

                    Err(ParseError::UnknownUnit(ident_slice))
                }

                fn parse_number<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                ) -> Result<Option<::slackers_units::data::RatioRepr>, ParseError<'a>> {
                    const TEN: ::slackers_units::data::NumberRepr = const {
                        let mut first = [0u8; size_of::<::slackers_units::data::NumberRepr>()];
                        first[size_of::<::slackers_units::data::NumberRepr>() - 1] = 10;
                        ::slackers_units::data::NumberRepr::from_be_bytes(first)
                    };

                    let start = ts.mark();
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());
                    let is_negative =
                        ::slackers_units::slk_tokenstream::consume_if!(ts, t, *t == b'-').is_some();
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());
                    let mut integer =
                        ::slackers_units::slk_tokenstream::consume_while!(ts, token, token.is_ascii_digit());
                    if ::slackers_units::slk_tokenstream::consume_if!(ts, token, *token == b'.').is_some() {
                        let decimal_is_negative =
                            ::slackers_units::slk_tokenstream::consume_if!(ts, t, *t == b'-').is_some();
                        let decimal = ::slackers_units::slk_tokenstream::consume_while!(
                            ts,
                            token,
                            token.is_ascii_digit()
                        );
                        let mut decimal_str =
                            Self::trim_end_matches(unsafe { str::from_utf8_unchecked(decimal) }, "0");
                        let decimal_length = decimal_str.len();

                        match (integer.is_empty(), decimal_str.is_empty()) {
                            (true, false) => integer = b"0",
                            (false, true) => decimal_str = "0",
                            (false, false) => {}
                            (true, true) => {
                                ts.reset(start);
                                return Ok(None);
                            }
                        }

                        let integer_str = unsafe { str::from_utf8_unchecked(integer) };

                        let parsed_integer = match integer_str.parse::<::slackers_units::data::NumberRepr>() {
                            Ok(value) => {
                                if is_negative {
                                    value.neg()
                                } else {
                                    value
                                }
                            }
                            Err(e) => {
                                return Err(ParseError::ParseIntFailure(e));
                            }
                        };
                        let parsed_decimal = match decimal_str.parse::<::slackers_units::data::NumberRepr>() {
                            Ok(value) => {
                                if decimal_is_negative {
                                    value.neg()
                                } else {
                                    value
                                }
                            }
                            Err(e) => {
                                return Err(ParseError::ParseIntFailure(e));
                            }
                        };
                        let potential_scientific_exponent =
                            if ::slackers_units::slk_tokenstream::consume_if!(ts, t, *t == b'e').is_some() {
                                let is_negative = ts.consume_if(|b| *b == b'-').is_some();
                                let exponent = ts.consume_while(|c| c.is_ascii_digit());
                                if exponent.is_empty() {
                                    return Err(ParseError::ExpectedExponent);
                                }
                                let exp_str = unsafe { str::from_utf8_unchecked(exponent) };
                                let exp = match exp_str.parse::<i32>() {
                                    Ok(v) => v,
                                    Err(e) => return Err(ParseError::I32ParseIntError(e)),
                                };
                                if is_negative { -exp } else { exp }
                            } else {
                                0
                            };

                        let denominator = TEN.checked_pow(decimal_length as u32).ok_or(ParseError::ScientificExponentOverflow(decimal_length as i32))?;

                        let true_numerator = parsed_integer.mul(denominator).add(parsed_decimal);

                        let sci_scale = ::slackers_units::data::RatioRepr::new_raw(
                            TEN.checked_pow(potential_scientific_exponent.abs().cast_unsigned()).ok_or(ParseError::ScientificExponentOverflow(potential_scientific_exponent))?,
                            ::slackers_units::data::NUMBER_REPR_ONE,
                        );
                        let mut rat = ::slackers_units::data::RatioRepr::new_raw(true_numerator, denominator);
                        if potential_scientific_exponent.is_negative() {
                            rat /= sci_scale;
                        } else {
                            rat *= sci_scale;
                        }

                        return Ok(Some(rat));
                    }
                    if integer.is_empty() {
                        return Ok(None);
                    }
                    let parsed_integer = match unsafe { str::from_utf8_unchecked(integer) }
                        .parse::<::slackers_units::data::NumberRepr>()
                    {
                        Ok(value) => value,
                        Err(e) => {
                            return Err(ParseError::ParseIntFailure(e));
                        }
                    };
                    let potential_scientific_exponent =
                        if ::slackers_units::slk_tokenstream::consume_if!(ts, t, *t == b'e').is_some() {
                            let is_negative = ts.consume_if(|b| *b == b'-').is_some();
                            let exponent = ts.consume_while(|c| c.is_ascii_digit());
                            if exponent.is_empty() {
                                return Err(ParseError::ExpectedExponent);
                            }
                            let exp_str = unsafe { str::from_utf8_unchecked(exponent) };
                            let exp = match exp_str.parse::<i32>() {
                                Ok(v) => v,
                                Err(e) => return Err(ParseError::I32ParseIntError(e)),
                            };
                            if is_negative { -exp } else { exp }
                        } else {
                            0
                        };
                    let sci_mult = TEN.checked_pow(potential_scientific_exponent.abs().cast_unsigned()).ok_or(ParseError::ScientificExponentOverflow(potential_scientific_exponent))?;

                    let mut rat = ::slackers_units::data::RatioRepr::new_raw(
                        parsed_integer,
                        ::slackers_units::data::NUMBER_REPR_ONE,
                    );

                    if potential_scientific_exponent.is_negative() {
                        rat /= sci_mult;
                    } else {
                        rat *= sci_mult;
                    }
                    if is_negative {
                        rat = -rat;
                    }
                    Ok(Some(rat))
                }

                const fn parse_integer<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                ) -> Result<i32, ParseError<'a>> {
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());

                    let integer_slice =
                        ::slackers_units::slk_tokenstream::consume_while!(ts, token, token.is_ascii_digit());
                    if integer_slice.is_empty() {
                        return Err(ParseError::ExpectedValue);
                    }

                    let int_str = unsafe { str::from_utf8_unchecked(integer_slice) };

                    match i32::from_str_radix(int_str, 10) {
                        Ok(int) => Ok(int),
                        Err(e) => Err(ParseError::I32ParseIntError(e)),
                    }
                }

                fn parse_full_expression<'a>(expr: &'a str) -> Result<ExprPiece, ParseError<'a>> {
                    let mut token_stream = ::slackers_units::slk_tokenstream::TokenStream::new(expr.as_bytes());
                    let mut got_number = false;
                    let r = Self::parse_mul(&mut token_stream, &mut got_number)?;

                    if !got_number {
                        return Err(ParseError::ExpectedNumberSomewhere);
                    }

                    token_stream.consume_while(|c| c.is_ascii_whitespace());

                    if !token_stream.is_empty() {
                        return Err(ParseError::TrailingBytes(token_stream.remainder()));
                    }

                    Ok(r)
                }

                fn parse_mul<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                    got_number: &mut bool,
                ) -> Result<ExprPiece, ParseError<'a>> {
                    ts.skip_while(|c| c.is_ascii_whitespace());
                    let expr_piece = Self::parse_pow(ts, got_number)?;
                    let mut fm = expr_piece.number_mult * expr_piece.other_multiplier;
                    let mut fv = expr_piece.uv;

                    ts.skip_while(|c| c.is_ascii_whitespace());
                    while let Some(op) = ts.consume_if_some(|c| match c {
                        b'*' => Some(Op::Mul),
                        b'/' => Some(Op::Div),
                        _ => None,
                    }) {
                        let expr_piece = Self::parse_pow(ts, got_number)?;
                        let multiplier = expr_piece.number_mult * expr_piece.other_multiplier;
                        let unit_vector = expr_piece.uv;

                        match op {
                            Op::Mul => {
                                fm *= multiplier;
                                fv.iter_mut().zip(unit_vector).for_each(|(fd, n)| *fd += n);
                            }
                            Op::Div => {
                                fm /= multiplier;
                                fv.iter_mut().zip(unit_vector).for_each(|(fd, n)| *fd -= n);
                            }
                        }
                        ts.skip_while(|c| c.is_ascii_whitespace());
                    }

                    Ok(ExprPiece {
                        number_mult: ::slackers_units::data::RATIO_REPR_ONE,
                        other_multiplier: fm,
                        uv: fv,
                    })
                }

                fn parse_pow<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                    got_number: &mut bool,
                ) -> Result<ExprPiece, ParseError<'a>> {
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());
                    let expr = Self::parse_atom(ts, got_number)?;
                    let mut unit_vector = expr.uv;
                    let power = if ts.consume_if(|token| *token == b'^').is_some() {
                        let integer = Self::parse_integer(ts)?;
                        integer
                    } else {
                        1
                    };

                    unit_vector.iter_mut().for_each(|dim| *dim *= power);
                    let original_multiplier = if power.is_negative() {
                        expr.other_multiplier.recip()
                    } else {
                        expr.other_multiplier
                    };

                    let mut start = ::slackers_units::data::RATIO_REPR_ONE;

                    for _ in 0..power.abs() {
                        start *= original_multiplier;
                    }
                    Ok(ExprPiece {
                        number_mult: slackers_units::data::RATIO_REPR_ONE,
                        other_multiplier: start * expr.number_mult,
                        uv: unit_vector,
                    })
                }
                fn parse_atom<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                    got_number: &mut bool,
                ) -> Result<ExprPiece, ParseError<'a>> {
                    let start = ts.mark();
                    match Self::parse_stand_alone_atom(ts, got_number) {
                        Ok(atom) => Ok(atom),
                        Err(e) => {
                            ts.reset(start);
                            ts.skip_while(|c| c.is_ascii_whitespace());
                            if ts.consume_if(|c| *c == b'(').is_none() {
                                return Err(e);
                            }
                            ts.skip_while(|c| c.is_ascii_whitespace());
                            let atom = Self::parse_mul(ts, got_number)?;
                            ts.skip_while(|c| c.is_ascii_whitespace());
                            if ts.consume_if(|c| *c == b')').is_none() {
                                return Err(ParseError::ExpectedClosingParen);
                            }
                            ts.skip_while(|c| c.is_ascii_whitespace());
                            Ok(ExprPiece {
                                number_mult: ::slackers_units::data::RATIO_REPR_ONE,
                                other_multiplier: atom.number_mult * atom.other_multiplier,
                                uv: atom.uv,
                            })
                        }
                    }
                }

                fn parse_stand_alone_atom<'a>(
                    ts: &mut ::slackers_units::slk_tokenstream::TokenStream<'a, u8>,
                    got_number: &mut bool,
                ) -> Result<ExprPiece, ParseError<'a>> {
                    ::slackers_units::slk_tokenstream::skip_while!(ts, token, token.is_ascii_whitespace());
                    let mut found_number = false;
                    let number_mult = match Self::parse_number(ts) {
                        Ok(Some(number)) => {
                            found_number = true;
                            *got_number = true;
                            number
                        }
                        Ok(None) => ::slackers_units::data::RATIO_REPR_ONE,
                        Err(e) => return Err(e),
                    };
                    let start = ts.mark();
                    let (prefix_mult, vect) = match Self::parse_ident(ts) {
                        Ok((prefix, unit)) => {
                            let prefix_multiplier = prefix
                                .map(|prefix| prefix.get_multiplier())
                                .unwrap_or(::slackers_units::Ratio::ONE);
                            let (unit_multiplier, unit_vector) = unit
                                .map(|unit| (unit.get_multiplier(), unit.get_vector()))
                                .unwrap_or((::slackers_units::data::RATIO_REPR_ONE, [0; #len]));
                            (prefix_multiplier * unit_multiplier, unit_vector)
                        }
                        Err(e) if !found_number => {
                            return Err(e);
                        }
                        Err(_) => {
                            ts.reset(start);
                            (::slackers_units::data::RatioRepr::ONE, [0; #len])
                        }
                    };

                    Ok(ExprPiece {
                        number_mult,
                        other_multiplier: prefix_mult,
                        uv: vect,
                    })
                }
            }
        }
    }

    pub fn generate_from_str(&self) -> TokenStream {
        let constrained = UnitVector::<true>(&self.unit_generic_names);
        let ud_names = UnitVector::<false>(&self.unit_generic_names);

        quote! {
            impl<#constrained
                B: ::slackers_units::traits::Conversion
                > core::str::FromStr for Unit<#ud_names B> {
                    type Err = ParseErrorOwned;
                    fn from_str(s: &str) -> Result<Self, Self::Err> {
                        Ok(RuntimeParser::parse(s)?)
                    }
                }
        }
    }
}

struct Vector<'a>(&'a [i32]);

impl ToTokens for Vector<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let values = self.0;
        tokens.extend(quote! {
            [
                #(
                    #values,
                )*
            ]
        });
    }
}
