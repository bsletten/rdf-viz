use std::collections::HashMap;

pub type NodeId = u32;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeTerm {
    Named(String),
    Blank(String),
    Literal {
        value: String,
        datatype: Option<String>,
        language: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: NodeId,
    pub term: NodeTerm,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub source: NodeId,
    pub target: NodeId,
    pub predicate: String,
}

#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    lookup: HashMap<NodeTerm, NodeId>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert `term` if it is not already present and return its id.
    pub fn intern(&mut self, term: NodeTerm) -> NodeId {
        if let Some(&id) = self.lookup.get(&term) {
            return id;
        }
        let id = self.nodes.len() as NodeId;
        self.nodes.push(Node {
            id,
            term: term.clone(),
        });
        self.lookup.insert(term, id);
        id
    }

    pub fn add_edge(&mut self, source: NodeId, target: NodeId, predicate: String) {
        self.edges.push(Edge {
            source,
            target,
            predicate,
        });
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iri(s: &str) -> NodeTerm {
        NodeTerm::Named(s.to_string())
    }

    fn lit(s: &str) -> NodeTerm {
        NodeTerm::Literal {
            value: s.to_string(),
            datatype: None,
            language: None,
        }
    }

    #[test]
    fn interning_deduplicates_nodes() {
        let mut g = Graph::new();
        let a = g.intern(iri("http://a"));
        let b = g.intern(iri("http://a"));
        assert_eq!(a, b);
        assert_eq!(g.node_count(), 1);
    }

    #[test]
    fn iri_and_literal_with_same_text_are_distinct() {
        let mut g = Graph::new();
        let i = g.intern(iri("foo"));
        let l = g.intern(lit("foo"));
        assert_ne!(i, l);
        assert_eq!(g.node_count(), 2);
    }

    #[test]
    fn edges_reference_existing_nodes() {
        let mut g = Graph::new();
        let s = g.intern(iri("http://s"));
        let o = g.intern(iri("http://o"));
        g.add_edge(s, o, "http://p".into());
        assert_eq!(g.edge_count(), 1);
        let e = &g.edges[0];
        assert_eq!(e.source, s);
        assert_eq!(e.target, o);
        assert_eq!(e.predicate, "http://p");
    }

    #[test]
    fn same_iri_as_subject_and_object_yields_one_node() {
        let mut g = Graph::new();
        let a = g.intern(iri("http://a"));
        let b = g.intern(iri("http://b"));
        // triple 1: a p b
        g.add_edge(a, b, "http://p".into());
        // triple 2: b p a — reuses existing ids
        g.add_edge(b, a, "http://p".into());
        assert_eq!(g.node_count(), 2);
        assert_eq!(g.edge_count(), 2);
    }
}
