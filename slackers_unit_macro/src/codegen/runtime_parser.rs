use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};

use crate::{
    compile_parser_impl::parsed_unit::DecimalWrapper, data::validated_sys::ValidatedSystem,
};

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
        let multipliers = self
            .runtime_unit_data
            .iter()
            .map(|runtime| DecimalWrapper(runtime.multiplier));
        let integer_repr = DecimalWrapper::get_integer();

        quote! {
            pub enum UnitType {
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
                            Self::#names => #multipliers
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
            .map(|runtime| format_ident!("{}", runtime.name))
            .collect();
        let len = self.prefix_class_count.div_ceil(8);
        let maps = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| &runtime.grouping_bitmap);
        let multiplier = self
            .runtime_prefix_data
            .iter()
            .map(|runtime| DecimalWrapper(runtime.multiplier));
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
                }
            }
        };
        quote! {
            pub enum Prefix {
                #(
                    #names,
                )*
            }

            #prefix_impls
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
