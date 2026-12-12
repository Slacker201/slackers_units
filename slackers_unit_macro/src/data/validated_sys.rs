use std::collections::BTreeMap;

use slk_bitmap::VariableSizeBitmap;
use syn::Ident;

use crate::data::{
    Id, RatioRepr, parser_data::DefaultBacker, registries::NameRegistry, unit_context::UnitContext,
};

type Operand1 = Box<[Ident]>;
type Operand2 = Box<[Ident]>;
type Result = Box<[Ident]>;

#[derive(Debug)]
pub struct ValidatedSystem {
    // System metadata
    pub sys_hash: Box<[u8]>,

    // Runtime parser
    pub runtime_unit_data: Box<[RuntimeUnitData]>,
    pub runtime_prefix_data: Box<[RuntimePrefixData]>,
    pub prefix_class_count: usize,
    pub unit_id_to_name: BTreeMap<Id, Ident>,
    pub prefix_id_to_name: BTreeMap<Id, Ident>,
    // Unit definition
    pub unit_generic_names: Box<[Ident]>,
    pub unit_phantom_data_names: Box<[Ident]>,
    pub unit_arith_generic_names: (Operand1, Operand2, Result),
    pub unit_context: UnitContext,
    pub default_backer: DefaultBacker,
}

#[derive(Default)]
pub struct ValidationContext<'a> {
    pub unit_to_id: Option<&'a NameRegistry>,
}

#[derive(Debug)]
pub struct RuntimeUnitData {
    pub name: Ident,
    pub shortest_alias: String,
    pub vector: Box<[i32]>,
    pub multiplier: RatioRepr,
    pub grouping_bitmap: VariableSizeBitmap,
}

#[derive(Debug)]
pub struct RuntimePrefixData {
    pub name: Ident,
    pub shortest_alias: String,
    pub multiplier: RatioRepr,
    pub should_print: bool,
    pub grouping_bitmap: VariableSizeBitmap,
}
