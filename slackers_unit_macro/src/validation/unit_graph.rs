use std::collections::BTreeMap;

use proc_macro2::Span;
use syn::Error;

use crate::{
    data::{
        Id, RatioRepr,
        parser_data::{EqualityExpression, System, UnitDefinition},
        unit_context::UnitContext,
    },
    validation::unit_graph::graph_context::GraphContext,
};

pub(crate) mod graph_context;
type IdToMetadata = BTreeMap<Id, (RatioRepr, Box<[i32]>)>;
impl System {
    pub(crate) fn reduce_unit_equations(
        &self,
        gc: &GraphContext,
        uc: &UnitContext,
    ) -> syn::Result<IdToMetadata> {
        let mut alias_to_id = BTreeMap::new();
        let mut id_to_node = BTreeMap::new();
        for unit in &self.units {
            for alias in &unit.aliases.aliases {
                alias_to_id.insert(alias.to_string(), unit.id);
            }
            id_to_node.insert(unit.id, unit);
        }
        let graph = Graph::new(&self.units, gc)?;
        let mut res = graph.reduce();

        let null_id_vector = res.iter().next().unwrap().1.1.iter().map(|_| 0).collect();

        res.insert(uc.null_id, (RatioRepr::ONE, null_id_vector));

        Ok(res)
    }
}
#[derive(Debug, Clone)]
struct Graph<'a> {
    nodes: BTreeMap<Id, GraphNode<'a>>,
    len: usize,
}

impl<'a> Graph<'a> {
    fn new(units: &'a [UnitDefinition<Id>], gc: &GraphContext) -> syn::Result<Self> {
        let mut nodes = BTreeMap::new();
        let mut len = 0;
        for unit in units {
            let mut node = GraphNode::new(unit);
            if let Some(v) = gc.base_to_vector_mapping.get(&node.id) {
                len = v.len();
                node.vmult = Some((RatioRepr::ONE, v.clone()));
            }
            nodes.insert(node.id, node);
        }

        let mut s = Graph { nodes, len };
        s.assert_acylic()?;
        s.flatten_dependancies();
        Ok(s)
    }
    fn assert_acylic(&self) -> syn::Result<()> {
        let mut nodes: Box<[_]> = self.nodes.values().collect();
        nodes.sort_by_key(|k| k.id.0);
        for node in nodes {
            let dependees = node.get_dependees(&self.nodes);
            if dependees.contains(&node.id) {
                return Err(Error::new(node.span, "Found cyclic dependancy"));
            }
        }

        Ok(())
    }
    fn flatten_dependancies(&mut self) {
        let mut ids_to_flatten: Vec<Id> = Vec::from_iter(self.nodes.keys())
            .into_iter()
            .copied()
            .collect();
        ids_to_flatten.sort();

        while let Some(self_id) = ids_to_flatten.pop() {
            match self
                .nodes
                .get(&self_id)
                .expect("This should always be a valid id")
                .try_flatten(&self.nodes, self.len)
            {
                Ok(vec) => {
                    self.nodes
                        .get_mut(&self_id)
                        .unwrap_or_else(|| panic!("line {} col {}", line!(), column!()))
                        .vmult = Some(vec);
                }
                Err(id) => {
                    ids_to_flatten.push(self_id);
                    ids_to_flatten.push(id);
                }
            }
        }
    }
    fn reduce(self) -> BTreeMap<Id, (RatioRepr, Box<[i32]>)> {
        let mut map = BTreeMap::new();
        #[allow(clippy::iter_over_hash_type)]
        for (id, node) in self.nodes {
            map.insert(id, node.vmult.expect("All vectors should be resolved"));
        }
        map
    }
}

#[derive(Debug, Clone)]
pub struct GraphNode<'a> {
    pub id: Id,
    pub eq: Option<&'a EqualityExpression<Id>>,
    pub edges: Box<[Id]>,
    pub vmult: Option<(RatioRepr, Box<[i32]>)>,

    pub span: Span,
}

impl<'a> GraphNode<'a> {
    fn new(ud: &'a UnitDefinition<Id>) -> Self {
        Self {
            id: ud.id,
            vmult: None,
            edges: ud
                .equality
                .as_ref()
                .map_or_default(EqualityExpression::get_children),
            eq: ud.equality.as_ref(),
            span: ud.span,
        }
    }

    fn get_dependees(&self, nodes: &BTreeMap<Id, GraphNode>) -> Box<[Id]> {
        if self.eq.is_none() {
            return Box::default();
        }
        let mut dependees = vec![];
        for edge in &self.edges {
            if let Some(node) = nodes.get(edge) {
                node.gd(nodes, &mut dependees);
            }
        }

        dependees.into_boxed_slice()
    }

    fn gd(&self, nodes: &BTreeMap<Id, GraphNode>, dependees: &mut Vec<Id>) {
        if dependees.contains(&self.id) {
            return;
        }

        dependees.push(self.id);

        if self.eq.is_none() {
            return;
        }

        for edge in &self.edges {
            if let Some(node) = nodes.get(edge) {
                node.gd(nodes, dependees);
            }
        }
    }
    fn try_flatten(
        &self,
        nodes: &BTreeMap<Id, GraphNode>,
        len: usize,
    ) -> Result<(RatioRepr, Box<[i32]>), Id> {
        let Some(eq) = self.eq else {
            return Ok(self
                .vmult
                .clone()
                .unwrap_or((RatioRepr::ONE, (0..len).map(|_| 0).collect())));
        };
        eq.try_get_vmult(nodes)
    }
}
