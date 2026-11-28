use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};

use crate::data::validated_sys::ValidatedSystem;

impl ValidatedSystem {
    pub(crate) fn generate_unit_enum(&self) -> TokenStream {
        let len = self.prefix_class_count.div_ceil(8);
        let names: Box<[_]> = self
            .runtime_unit_data
            .iter()
            .map(|runtime| format_ident!("{}", runtime.name))
            .collect();
        let vectors = self
            .runtime_unit_data
            .iter()
            .map(|runtime| Vector(&runtime.vector));
        let maps = self
            .runtime_unit_data
            .iter()
            .map(|runtime| &runtime.grouping_bitmap);

        quote! {
            pub(crate) enum UnitType {
                #(#names,)*
            }

            impl UnitType {
                pub fn to_vector(&self) -> &[i32] {
                    match self {
                        #(
                            Self::#names => &#vectors,
                        )*
                    }
                }

                pub fn get_bitmap(&self) -> &'static ::slackers_units::slk_bitmap::Bitmap<#len> {
                    match self {
                        #(
                            Self::#names => &#maps,
                        )*
                    }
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
