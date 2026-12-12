use quote::ToTokens;

use crate::data::validated_sys::ValidatedSystem;

mod runtime_parser;
mod unit_definition;
mod unit_macro;
mod ut_macro;

impl ToTokens for ValidatedSystem {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.generate_unit_definition());
        tokens.extend(self.generate_unit_arithmatic_impl());
        tokens.extend(self.generate_new());
        tokens.extend(self.generate_unit_debug());
        tokens.extend(self.generate_unit_trait());
        tokens.extend(self.generate_debug_solver());
        tokens.extend(self.generate_extra_helper_functions());
        #[cfg(feature = "serde")]
        tokens.extend(self.generate_serde());
        tokens.extend(self.generate_unit_macro_impl());
        tokens.extend(self.generate_ut_macro_impl());
        tokens.extend(self.generate_unit_enum());
        tokens.extend(self.generate_prefix_enum());
        tokens.extend(self.generate_unit_parse_trie());
        tokens.extend(self.generate_prefix_parse_trie());
        tokens.extend(self.generate_parser());
        tokens.extend(self.generate_from_str());
        tokens.extend(self.generate_parse_error_printers());
    }
}
