use syn::{Token, parse::Parse};

use crate::data::parser_data::{DefaultBacker, default_backer};

impl Parse for DefaultBacker {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _ = input.parse::<default_backer>()?;
        let backer = input.parse()?;
        let _ = input.parse::<Token![;]>()?;
        Ok(Self { backer })
    }
}
