use std::collections::BTreeMap;

use num_rational::Ratio;
use proc_macro2::Span;
use slk_tokenstream::TokenStream;
use syn::{
    Error, Ident, LitFloat, LitInt, Token, parenthesized,
    parse::{Parse, ParseStream},
};

use crate::{
    data::{
        Id, NumberRepr, RatioRepr,
        parser_data::{EqOpt, EqualityExpression, Op},
        unit_context::UnitContext,
    },
    validation::unit_graph::GraphNode,
};

impl EqOpt<Id> {
    fn get_children(&self) -> Box<[Id]> {
        let mut v = vec![];
        match self {
            EqOpt::Multiply {
                first,
                next,
                span: _,
            } => {
                first.gc(&mut v);
                next.iter().for_each(|node| node.1.gc(&mut v));
            }
            EqOpt::Pow {
                lhs,
                pow: _,
                span: _,
            } => {
                lhs.gc(&mut v);
            }
            EqOpt::Atom {
                multiplier: _,
                unit: _,
                span: _,
            } => {}
        }
        v.into_boxed_slice()
    }

    fn gc(&self, v: &mut Vec<Id>) {
        match self {
            EqOpt::Multiply {
                first,
                next,
                span: _,
            } => {
                first.gc(v);
                next.iter().for_each(|node| node.1.gc(v));
            }
            EqOpt::Pow {
                lhs,
                pow: _,
                span: _,
            } => {
                lhs.gc(v);
            }
            EqOpt::Atom {
                multiplier: _,
                unit,
                span: _,
            } => {
                v.push(*unit);
            }
        }
    }
    fn try_get_vmult(
        &self,
        nodes: &BTreeMap<Id, GraphNode>,
    ) -> Result<(RatioRepr, Box<[i32]>), Id> {
        match self {
            EqOpt::Multiply {
                first,
                next,
                span: _,
            } => {
                let (mut f_mult, mut f_vec) = first.try_get_vmult(nodes)?;
                for (op, expr) in next {
                    let (op, (mult, vec)) = (*op, expr.try_get_vmult(nodes)?);
                    if op == Op::Mul {
                        f_mult *= mult;
                        f_vec.iter_mut().zip(vec).for_each(|(a, b)| *a += b);
                    } else {
                        f_mult /= mult;
                        f_vec.iter_mut().zip(vec).for_each(|(a, b)| *a -= b);
                    }
                }
                Ok((f_mult, f_vec))
            }
            EqOpt::Pow { lhs, pow, span: _ } => {
                let (o_mult, mut o_vec) = lhs.try_get_vmult(nodes)?;
                let mut mult = RatioRepr::ONE;
                if pow.is_negative() {
                    o_vec.iter_mut().for_each(|v| *v /= pow.abs());
                    for _ in 0..pow.abs() {
                        mult /= o_mult;
                    }
                } else {
                    o_vec.iter_mut().for_each(|v| *v *= pow);
                    for _ in 0..pow.abs() {
                        mult *= o_mult;
                    }
                }
                Ok((mult, o_vec))
            }
            EqOpt::Atom {
                multiplier,
                unit,
                span: _,
            } => {
                let Some(node) = nodes.get(unit) else {
                    let (_id, node) = nodes.iter().find(|(_, node)| node.vmult.is_some()).unwrap();
                    let vector = node.vmult.clone().unwrap().1.clone();
                    let v = (Ratio::ONE, vector);
                    return Ok(v);
                };
                let Some((mult, vec)) = &node.vmult else {
                    return Err(node.id);
                };
                Ok((multiplier * mult, vec.clone()))
            }
        }
    }
}

impl EqualityExpression<Id> {
    pub(crate) fn get_children(&self) -> Box<[Id]> {
        self.inner.get_children()
    }
    pub(crate) fn try_get_vmult(
        &self,
        nodes: &BTreeMap<Id, GraphNode>,
    ) -> Result<(RatioRepr, Box<[i32]>), Id> {
        self.inner.try_get_vmult(nodes)
    }
}

syn::custom_keyword!(equivalent);
syn::custom_keyword!(eq);

impl Parse for EqualityExpression<String> {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let start_span = if input.peek(eq) {
            input.parse::<eq>()?.span
        } else if input.peek(equivalent) {
            input.parse::<equivalent>()?.span
        } else {
            return Err(Error::new(input.span(), "Expected `eq` or `equivalent`"));
        };
        let _ = input.parse::<Token![=]>()?;

        let backer: Vec<u8> = input.to_string().into_bytes();
        let mut ts = TokenStream::new(&backer);

        let expr = EqOpt::parse_mul(input, &mut ts, true, input.span())?;
        let end_span = input.parse::<Token![,]>()?.span;
        Ok(Self {
            inner: expr,
            span: start_span.join(end_span).unwrap_or(start_span),
        })
    }
}

impl EqOpt<String> {
    pub fn resolve_suffixes(self, unit_context: &UnitContext) -> syn::Result<EqOpt<Id>> {
        let r = match self {
            EqOpt::Multiply { first, next, span } => EqOpt::Multiply {
                first: Box::new(first.resolve_suffixes(unit_context)?),
                span,
                next: next
                    .into_iter()
                    .map(|(op, next)| next.resolve_suffixes(unit_context).map(|q| (op, q)))
                    .collect::<Result<_, _>>()?,
            },
            EqOpt::Pow { lhs, pow, span } => EqOpt::Pow {
                lhs: Box::new(lhs.resolve_suffixes(unit_context)?),
                pow,
                span,
            },
            EqOpt::Atom {
                multiplier,
                unit,
                span,
            } => {
                let (new_multiplier, unit_id) = unit_context.parse_suffix(&unit, span)?;
                EqOpt::Atom {
                    multiplier: new_multiplier * multiplier,
                    unit: unit_id,
                    span,
                }
            }
        };
        Ok(r)
    }
}

const TEN: NumberRepr = const {
    let mut v = [0; size_of::<NumberRepr>()];
    v[size_of::<NumberRepr>() - 1] = 10;
    NumberRepr::from_be_bytes(v)
};

impl EqOpt<String> {
    pub fn parse_mul(
        input: ParseStream,
        ts: &mut TokenStream<'_, u8>,
        allow_num: bool,
        start_span: Span,
    ) -> syn::Result<Self> {
        ts.skip_if(u8::is_ascii_whitespace);
        let first = Self::parse_pow(input, ts, allow_num, start_span)?;

        let mut next = vec![];
        let mut last_span = first.span();

        while let Some(op) = Self::parse_op(input, ts) {
            ts.skip_while(u8::is_ascii_whitespace);
            let n = Self::parse_pow(input, ts, allow_num, start_span)?;
            last_span = last_span.join(n.span()).unwrap_or(last_span);
            next.push((op, n));
            ts.skip_while(u8::is_ascii_whitespace);
        }

        Ok(Self::Multiply {
            next: next.into_boxed_slice(),
            span: first.span().join(last_span).unwrap_or(first.span()),
            first: Box::new(first),
        })
    }

    fn parse_pow(
        input: ParseStream,
        ts: &mut TokenStream<'_, u8>,
        allow_num: bool,
        start_span: Span,
    ) -> syn::Result<Self> {
        ts.skip_while(u8::is_ascii_whitespace);
        let Ok(atom) = Self::parse_atom(input, ts, allow_num, start_span) else {
            return Err(Error::new(
                start_span,
                "Expected Number, Identifier, or '('",
            ));
        };
        ts.skip_while(u8::is_ascii_whitespace);

        if ts.consume_if(|c| *c == b'^').is_some() {
            let _ = input.parse::<Token![^]>()?;
            let is_negative = ts.consume_if(|c| *c == b'-').is_some();
            if is_negative {
                let _ = input.parse::<Token![-]>()?;
            }
            let _ = input.parse::<LitInt>()?;
            ts.skip_while(u8::is_ascii_whitespace);
            let ascii_digit = ts.consume_while(u8::is_ascii_digit);
            let s = unsafe { str::from_utf8_unchecked(ascii_digit) };
            let mut pow = s
                .parse::<i32>()
                .map_err(|e| syn::Error::new(start_span, e))?;

            if is_negative {
                pow = -pow;
            }

            return Ok(Self::Pow {
                lhs: Box::new(atom),
                pow,
                span: start_span,
            });
        }

        Ok(Self::Pow {
            lhs: Box::new(atom),
            pow: 1,
            span: start_span,
        })
    }

    fn parse_atom(
        input: ParseStream,
        ts: &mut TokenStream<'_, u8>,
        allow_num: bool,
        start_span: Span,
    ) -> syn::Result<Self> {
        ts.skip_while(u8::is_ascii_whitespace);

        if let Ok(num) = Self::parse_number(input, ts, allow_num, start_span) {
            let self_ident = Self::Atom {
                multiplier: num,
                unit: String::new(),
                span: start_span,
            };
            let start = ts.mark();
            if Self::parse_ident(&input.fork(), ts, start_span).is_ok() {
                ts.reset(start);
                let mult = Self::parse_mul(input, ts, allow_num, start_span)?;
                Ok(Self::Multiply {
                    first: Box::new(self_ident),
                    next: Box::from([(Op::Mul, mult)]),
                    span: start_span,
                })
            } else {
                Ok(self_ident)
            }
        } else if let Ok(ident) = Self::parse_ident(input, ts, start_span) {
            Ok(Self::Atom {
                multiplier: RatioRepr::ONE,
                unit: ident,
                span: start_span,
            })
        } else {
            let parened;
            parenthesized!(parened in input);
            let _ = ts.consume_if(|c| *c == b'(').ok_or(Error::new(
                start_span,
                "Expected '(', Number, or Identifier",
            ))?;
            let atom = Self::parse_atom(&parened, ts, allow_num, start_span)?;
            let _ = ts
                .consume_if(|c| *c == b')')
                .ok_or(Error::new(start_span, "Expected ')'"))?;
            Ok(atom)
        }
    }

    fn parse_op(input: ParseStream, ts: &mut TokenStream<'_, u8>) -> Option<Op> {
        ts.skip_while(u8::is_ascii_whitespace);
        ts.consume_if_some(|v| match *v {
            b'*' => {
                let _ = input.parse::<Token![*]>();
                Some(Op::Mul)
            }
            b'/' => {
                let _ = input.parse::<Token![/]>();
                Some(Op::Div)
            }
            _ => None,
        })
    }

    pub fn parse_number(
        input: ParseStream,
        ts: &mut TokenStream<'_, u8>,
        allow_num: bool,
        start_span: Span,
    ) -> syn::Result<RatioRepr> {
        if !allow_num {
            return Err(Error::new(start_span, "Expected Identifier"));
        }
        let start = ts.mark();
        if let Some(float) = Self::parse_float(ts) {
            let _ = input.parse::<LitFloat>()?;
            return Ok(float);
        }
        ts.reset(start);
        if let Some(fraction) = Self::parse_fraction(ts) {
            let _ = input.parse::<LitInt>()?;
            let _ = input.parse::<Token![/]>()?;
            let _ = input.parse::<LitInt>()?;
            return Ok(fraction);
        }
        ts.reset(start);
        if let Some(integer) = Self::parse_integer(ts) {
            let _ = input.parse::<LitInt>()?;
            return Ok(integer);
        }
        ts.reset(start);

        Err(Error::new(start_span, "Expected Number"))
    }

    fn parse_float(ts: &mut TokenStream<'_, u8>) -> Option<RatioRepr> {
        let start = ts.mark();
        if let Some(sci_not) = Self::parse_scientific_notation(ts) {
            return Some(sci_not);
        }
        ts.reset(start);
        ts.skip_while(u8::is_ascii_whitespace);
        let is_negative = ts.consume_if(|c| *c == b'-').is_some();
        ts.skip_while(u8::is_ascii_whitespace);
        let mut integer_portion = ts.consume_while(u8::is_ascii_digit);
        let _ = ts.expect(|c| *c == b'.', start)?;
        let mut decimal_portion = ts.consume_while(u8::is_ascii_digit);

        match (integer_portion.is_empty(), decimal_portion.is_empty()) {
            (true, true) => {
                ts.reset(start);
                return None;
            }
            (true, false) => {
                integer_portion = b"0";
            }
            (false, true) => {
                decimal_portion = b"0";
            }
            (false, false) => {}
        }

        let integer_str = unsafe { str::from_utf8_unchecked(integer_portion) };
        let decimal_str = unsafe { str::from_utf8_unchecked(decimal_portion) };

        let integer_value = integer_str
            .parse::<NumberRepr>()
            .inspect_err(|_| {
                ts.reset(start);
            })
            .ok()?;
        let decimal_value = decimal_str
            .parse::<NumberRepr>()
            .inspect_err(|_| {
                ts.reset(start);
            })
            .ok()?;

        let decimal_len = u32::try_from(decimal_str.trim_end_matches('0').len())
            .expect("hey bud thats a long af decimal");

        let denom = TEN.pow(decimal_len);

        let numer = {
            let value = integer_value * denom + decimal_value;
            if is_negative { -value } else { value }
        };
        Some(RatioRepr::new_raw(numer, denom))
    }

    fn parse_integer(ts: &mut TokenStream<'_, u8>) -> Option<RatioRepr> {
        let start = ts.mark();
        ts.skip_while(u8::is_ascii_whitespace);
        let is_negative = ts.consume_if(|c| *c == b'-').is_some();
        ts.skip_while(u8::is_ascii_whitespace);
        let integer_portion = ts.consume_while(u8::is_ascii_digit);
        if integer_portion.is_empty() {
            None
        } else {
            let integer_str = unsafe { str::from_utf8_unchecked(integer_portion) };
            let integer = integer_str
                .parse::<NumberRepr>()
                .inspect_err(|_| {
                    ts.reset(start);
                })
                .ok()?;

            let integer = if is_negative { -integer } else { integer };
            Some(RatioRepr::from_integer(integer))
        }
    }

    fn parse_scientific_notation(ts: &mut TokenStream<'_, u8>) -> Option<RatioRepr> {
        let start = ts.mark();
        let integer = Self::parse_integer(ts)?;
        let _ = ts.expect(|c| *c == b'e', start)?;
        let is_negative = ts.consume_if(|c| *c == b'-').is_some();
        let number = ts.consume_while(u8::is_ascii_digit);

        if number.is_empty() {
            None
        } else {
            let s = unsafe { str::from_utf8_unchecked(number) };
            let number = s
                .parse::<u32>()
                .inspect_err(|_| {
                    ts.reset(start);
                })
                .ok()?;

            let mult = RatioRepr::from_integer(TEN.pow(number));

            let mult = if is_negative { mult.recip() } else { mult };

            Some(integer * mult)
        }
    }

    fn parse_fraction(ts: &mut TokenStream<'_, u8>) -> Option<RatioRepr> {
        let start = ts.mark();
        ts.skip_while(u8::is_ascii_whitespace);
        let is_negative = ts.consume_if(|c| *c == b'-').is_some();
        ts.skip_while(u8::is_ascii_whitespace);
        let numer_portion = ts.consume_while(u8::is_ascii_digit);
        ts.skip_while(u8::is_ascii_whitespace);
        let _ = ts.expect(|c| *c == b'/', start)?;
        ts.skip_while(u8::is_ascii_whitespace);
        let denom_portion = ts.consume_while(u8::is_ascii_digit);

        if numer_portion.is_empty() || denom_portion.is_empty() {
            ts.reset(start);
            None
        } else {
            let numer_str = unsafe { str::from_utf8_unchecked(numer_portion) };
            let denom_str = unsafe { str::from_utf8_unchecked(denom_portion) };

            let numer = numer_str
                .parse::<NumberRepr>()
                .inspect_err(|_| {
                    ts.reset(start);
                })
                .ok()?;
            let denom = denom_str
                .parse::<NumberRepr>()
                .inspect_err(|_| {
                    ts.reset(start);
                })
                .ok()?;

            if is_negative {
                Some(-Ratio::new(numer, denom))
            } else {
                Some(Ratio::new(numer, denom))
            }
        }
    }

    fn parse_ident(
        input: ParseStream,
        ts: &mut TokenStream<'_, u8>,
        start_span: Span,
    ) -> syn::Result<String> {
        let start = ts.mark();
        ts.skip_while(u8::is_ascii_whitespace);
        let ident = ts.consume_while(|c| c.is_ascii_alphabetic() || *c == b'_');

        if ident.is_empty() {
            ts.reset(start);
            return Err(Error::new(start_span, "Expected Identifier"));
        }
        let _ = input.parse::<Ident>();
        Ok(unsafe { str::from_utf8_unchecked(ident) }.to_string())
    }
}
