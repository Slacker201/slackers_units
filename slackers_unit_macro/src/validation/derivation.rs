use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use quote::{format_ident, quote};
use slk_bitmap::VariableSizeBitmap;
use syn::Ident;

use crate::data::{
    Id, RatioRepr,
    parser_data::{
        Aliases, BaseDefinition, EqOpt, EqualityExpression, PrefixClasses, PrefixDefinition,
        System, UnitDefinition,
    },
    registries::NameRegistry,
    unit_context::UnitContext,
    validated_sys::{RuntimePrefixData, RuntimeUnitData},
};
type Operand1 = Box<[Ident]>;
type Operand2 = Box<[Ident]>;
type Result = Box<[Ident]>;

type IdToMetadata = BTreeMap<Id, (RatioRepr, Box<[i32]>)>;

impl System {
    pub fn get_unit_generic_names(&self) -> Box<[Ident]> {
        self.bases
            .iter()
            .map(|bd| format_ident!("Generic{}", &bd.unit))
            .collect()
    }
    pub fn get_unit_phantom_data_names(&self) -> Box<[Ident]> {
        (0..self.bases.len())
            .map(|idx| format_ident!("_pd_marker_{idx}"))
            .collect()
    }
    pub fn get_unit_arith_generic_names(&self) -> (Operand1, Operand2, Result) {
        (
            (0..self.bases.len())
                .map(|idx| format_ident!("Operand1{idx}"))
                .collect(),
            (0..self.bases.len())
                .map(|idx| format_ident!("Operand2{idx}"))
                .collect(),
            (0..self.bases.len())
                .map(|idx| format_ident!("Result{idx}"))
                .collect(),
        )
    }
    pub fn get_bitmaps(&self) -> (usize, Box<[VariableSizeBitmap]>, Box<[VariableSizeBitmap]>) {
        let mut prefix_classes = BTreeMap::new();
        let mut idx = 0usize;
        for item in self
            .prefixes
            .iter()
            .flat_map(|prefix| &prefix.groups.allowed_groups)
            .chain(
                self.units
                    .iter()
                    .flat_map(|unit_def| &unit_def.prefix_groups.allowed_groups),
            )
        {
            prefix_classes.entry(item).or_insert_with(|| {
                idx += 1;
                idx
            });
        }
        let len = prefix_classes.len();
        (
            prefix_classes.len(),
            self.units
                .iter()
                .map(|unit_def| {
                    let mut map = VariableSizeBitmap::new(quote! {::slackers_units::slk_bitmap});
                    map.set_size(len);
                    for prefix in &unit_def.prefix_groups.allowed_groups {
                        map.set(*prefix_classes.get(prefix).expect("prefix should exist"));
                    }
                    map
                })
                .collect(),
            self.prefixes
                .iter()
                .map(|prefix_def| {
                    let mut map = VariableSizeBitmap::new(quote! {::slackers_units::slk_bitmap});
                    map.set_size(len);
                    for prefix in &prefix_def.groups.allowed_groups {
                        map.set(*prefix_classes.get(prefix).expect("prefix should exist"));
                    }
                    map
                })
                .collect(),
        )
    }
    pub fn get_runtime_unit_data(
        &self,
        id_to_metadata: &IdToMetadata,
        group_bitmaps: &[VariableSizeBitmap],
    ) -> Box<[RuntimeUnitData]> {
        self.units
            .iter()
            .zip(group_bitmaps)
            .map(|(unit_def, bitmap)| {
                let (multiplier, vector) =
                    id_to_metadata.get(&unit_def.id).expect("id should exist");
                RuntimeUnitData {
                    name: unit_def.name.clone(),
                    vector: vector.clone(),
                    shortest_alias: unit_def.aliases.find_shortest(),
                    multiplier: *multiplier,
                    grouping_bitmap: bitmap.clone(),
                }
            })
            .collect()
    }
    pub fn get_runtime_prefix_data(
        &self,
        prefix_bitmaps: &[VariableSizeBitmap],
    ) -> Box<[RuntimePrefixData]> {
        self.prefixes
            .iter()
            .zip(prefix_bitmaps)
            .map(|(prefix_def, group_bitmap)| RuntimePrefixData {
                name: prefix_def.name.clone(),
                shortest_alias: prefix_def.aliases.find_shortest(),
                multiplier: prefix_def.multiplier,
                should_print: prefix_def.should_print,
                grouping_bitmap: group_bitmap.clone(),
            })
            .collect()
    }
    pub fn get_id_to_name(&self) -> (BTreeMap<Id, Ident>, BTreeMap<Id, Ident>) {
        (
            self.prefixes
                .iter()
                .map(|prefix_def| (prefix_def.id, prefix_def.name.clone()))
                .collect(),
            self.units
                .iter()
                .map(|unit_def| (unit_def.id, unit_def.name.clone()))
                .collect(),
        )
    }
    pub fn get_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

impl Hash for System {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.units.hash(state);
        self.prefixes.hash(state);
        self.bases.hash(state);
        self.unit_registry.hash(state);
        self.unit_context.hash(state);
    }
}

impl Hash for UnitDefinition<Id> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.id.hash(state);
        self.aliases.hash(state);
        self.prefix_groups.hash(state);
        self.equality.hash(state);
    }
}

impl Hash for Aliases {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.aliases.hash(state);
    }
}

impl Hash for PrefixClasses {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.allowed_groups.hash(state);
    }
}

impl Hash for EqualityExpression<Id> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}
impl Hash for EqOpt<Id> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }
}

impl Hash for PrefixDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.id.hash(state);
        self.multiplier.hash(state);
        self.aliases.hash(state);
        self.groups.hash(state);
    }
}

impl Hash for BaseDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.unit.hash(state);
    }
}

impl Hash for NameRegistry {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id_counter.hash(state);
    }
}

impl Hash for UnitContext {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.unit_trie.hash(state);
        self.prefix_trie.hash(state);
        let mut kv_refs: Box<[_]> = self.prefix_id_to_multiplier.iter().collect();
        kv_refs.sort_by_key(|(byte, _)| **byte);
        kv_refs.hash(state);
        let mut kv_refs: Box<[_]> = self.unit_id_to_vector.iter().collect();
        kv_refs.sort_by_key(|(byte, _)| **byte);
        kv_refs.hash(state);
        self.prefix_data.hash(state);
        self.unit_alias_to_id.hash(state);
    }
}

impl Aliases {
    fn find_shortest(&self) -> String {
        let mut shortest = None;
        let mut shortest_len = usize::MAX;
        for alias in &self.aliases {
            let al = alias.to_string();
            let a_len = al.len();
            if a_len < shortest_len {
                shortest_len = a_len;
                shortest = Some(al);
            }
        }

        shortest.unwrap_or_default()
    }
}
