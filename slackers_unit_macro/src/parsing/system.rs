use proc_macro2::Span;
use quote::format_ident;
use syn::{Error, parse::Parse, parse_quote};

use crate::data::{
    parser_data::{
        Aliases, BaseDefinition, DefaultBacker, PrefixClasses, PrefixDefinition, System,
        UnitDefinition, base, default_backer, prefix, unit,
    },
    registries::NameRegistry,
    unit_context::UnitContext,
};

impl Parse for System {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut prefixes = vec![];
        let mut bases = vec![];
        let mut unit_registry = NameRegistry::new();
        let mut prefix_registry = NameRegistry::new();
        let path = module_path_extractor::get_pseudo_module_path();
        let null_id = unit_registry.get_id("");
        let mut units = vec![];
        let mut db = None;

        loop {
            if input.peek(unit) {
                units.push(UnitDefinition::<String>::parse(input, &mut unit_registry)?);
                continue;
            }
            if input.peek(prefix) {
                prefixes.push(PrefixDefinition::parse(input, &mut prefix_registry)?);
                continue;
            }
            if input.peek(base) {
                bases.push(BaseDefinition::parse(input)?);
                continue;
            }
            if input.peek(default_backer) {
                if db.is_some() {
                    return Err(Error::new(
                        input.span(),
                        "Only 1 default backer may be declared",
                    ));
                }
                db = Some(DefaultBacker::parse(input)?);
            }

            if input.is_empty() {
                break;
            }
            return Err(Error::new(input.span(), "Expected eof"));
        }
        units.push(UnitDefinition {
            name: format_ident!("null_value"),
            id: null_id,
            aliases: Aliases::new_empty(),
            prefix_groups: PrefixClasses::default(),
            equality: None,
            span: Span::call_site(),
        });
        let default_backer = db.unwrap_or(DefaultBacker {
            backer: parse_quote!(f64),
        });

        let unit_context =
            UnitContext::new(&units, &prefixes, null_id, path, &default_backer.backer);

        let units: Box<[UnitDefinition<crate::data::Id>]> = units
            .into_iter()
            .map(|unit| unit.resolve_suffixes(&unit_context))
            .collect::<Result<_, _>>()?;

        Ok(Self {
            unit_context,
            units,
            prefixes: prefixes.into_boxed_slice(),
            bases: bases.into_boxed_slice(),
            unit_registry,
            default_backer,
        })
    }
}
