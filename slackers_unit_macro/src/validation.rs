use crate::data::{
    parser_data::System,
    validated_sys::{ValidatedSystem, ValidationContext},
};

pub mod bases;
pub mod derivation;
pub mod pure;
pub mod unit_graph;

impl System {
    pub fn validate(self) -> syn::Result<ValidatedSystem> {
        self.minimum_one_base()?;
        self.no_colliding_aliases()?;

        let mut vc = ValidationContext {
            unit_to_id: Some(&self.unit_registry),
        };
        self.no_bases_are_derived(&vc)?;
        let graph_context = self.validate_matched_bases(&mut vc)?;
        let unit_id_to_vector = self.reduce_unit_equations(&graph_context, &self.unit_context)?;
        let sys_hash = self.get_hash();
        let unit_generic_names = self.get_unit_generic_names();
        let unit_phantom_data_names = self.get_unit_phantom_data_names();
        let unit_arith_generic_names = self.get_unit_arith_generic_names();
        let (prefix_class_count, unit_bitmaps, prefix_bitmaps) = self.get_bitmaps();
        let runtime_unit_data = self.get_runtime_unit_data(&unit_id_to_vector, &unit_bitmaps);
        let runtime_prefix_data = self.get_runtime_prefix_data(&prefix_bitmaps);
        let (prefix_id_to_name, unit_id_to_name) = self.get_id_to_name();

        let mut unit_context = self.unit_context;

        unit_context.unit_id_to_vector = unit_id_to_vector;

        Ok(ValidatedSystem {
            sys_hash: Box::new(sys_hash.to_be_bytes()),
            unit_generic_names,
            unit_phantom_data_names,
            unit_arith_generic_names,
            unit_context,
            unit_id_to_name,
            prefix_id_to_name,
            prefix_class_count,
            runtime_unit_data,
            runtime_prefix_data,
            default_backer: self.default_backer,
        })
    }
}
