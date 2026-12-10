use slk_tokenstream::TokenStream;
use syn::{Error, Ident, Token, braced, parse::Parse};

use crate::data::{
    RatioRepr,
    parser_data::{
        Aliases, EqOpt, PrefixClasses, PrefixDefinition, aliases, dont_print, mult, multiplier,
        prefix, prefix_classes,
    },
    registries::NameRegistry,
};

impl PrefixDefinition {
    pub fn parse(input: syn::parse::ParseStream, registry: &mut NameRegistry) -> syn::Result<Self> {
        let _ = input.parse::<prefix>()?;
        let name = input.parse::<Ident>()?;

        let body;
        let _ = braced!(body in input);

        let mut sm = None;
        let mut p_classes = None;
        let mut alia = Aliases::new_empty();
        let mut sp = true;

        loop {
            if body.peek(mult) || body.peek(multiplier) && sm.is_none() {
                if body.peek(mult) {
                    let _ = body.parse::<mult>()?;
                } else {
                    let _ = body.parse::<multiplier>()?;
                }
                let _ = body.parse::<Token![=]>()?;
                sm = Some(Self::parse_number(&body)?);
                let _ = body.parse::<Token![,]>()?;
                continue;
            }
            if body.peek(aliases) {
                alia = Aliases::parse(&body)?;
                continue;
            }
            if body.peek(prefix_classes) {
                p_classes = Some(PrefixClasses::parse(&body)?);
                continue;
            }
            if body.peek(dont_print) {
                let _ = body.parse::<dont_print>()?;
                let _ = body.parse::<Token![,]>()?;
                sp = false;
                continue;
            }

            if body.is_empty() {
                break;
            }
            return Err(Error::new(body.span(), "Expected `}`"));
        }

        let Some(multiplier) = sm else {
            return Err(Error::new(
                body.span(),
                "Please provide a multiplication factor: `mult = 1.3`, `multiplier = 1/10`",
            ));
        };

        let id = match registry.try_get(&name.to_string(), name.span()) {
            Ok(_) => {
                return Err(Error::new(
                    name.span(),
                    format!("Found duplicate prefix name '{name}'"),
                ));
            }
            Err(_) => registry.get_id(name.to_string()),
        };

        alia.register_aliases(id, registry)?;

        Ok(Self {
            name,
            id,
            multiplier,
            aliases: alia,
            should_print: sp,
            groups: p_classes.unwrap_or_default(),
        })
    }
}

impl PrefixDefinition {
    fn parse_number(input: syn::parse::ParseStream) -> syn::Result<RatioRepr> {
        let backer = input.to_string().into_bytes();
        let mut ts = TokenStream::new(&backer);
        EqOpt::<String>::parse_number(input, &mut ts, true, input.span())
    }
}
