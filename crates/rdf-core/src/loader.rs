use crate::graph::{Graph, NodeId, NodeTerm};
use oxrdf::{GraphName, NamedOrBlankNode, Term};
use oxrdfio::{RdfFormat as OxFormat, RdfParser};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdfFormat {
    Turtle,
    NTriples,
    NQuads,
}

impl RdfFormat {
    /// Guess a format from a filename or extension. Defaults to Turtle if unknown.
    pub fn from_extension(name_or_ext: &str) -> Self {
        let ext = name_or_ext
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match ext.as_str() {
            "nt" => Self::NTriples,
            "nq" => Self::NQuads,
            _ => Self::Turtle,
        }
    }

    fn to_ox(self) -> OxFormat {
        match self {
            Self::Turtle => OxFormat::Turtle,
            Self::NTriples => OxFormat::NTriples,
            Self::NQuads => OxFormat::NQuads,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("parse error: {0}")]
    Parse(String),
}

pub fn load_from_bytes(bytes: &[u8], format: RdfFormat) -> Result<Graph, LoadError> {
    let mut graph = Graph::new();
    let mut saw_named_graph = false;

    for quad in RdfParser::from_format(format.to_ox()).for_slice(bytes) {
        let quad = quad.map_err(|e| LoadError::Parse(e.to_string()))?;

        if !matches!(quad.graph_name, GraphName::DefaultGraph) {
            saw_named_graph = true;
        }

        let subject = subject_term(quad.subject);
        let predicate = quad.predicate.into_string();
        let object = object_term(quad.object);

        let s_id = graph.intern(subject);
        let o_id: NodeId = graph.intern(object);
        graph.add_edge(s_id, o_id, predicate);
    }

    if saw_named_graph {
        log::debug!("loader: named graphs seen but not yet surfaced in UI");
    }

    Ok(graph)
}

pub fn load_from_str(text: &str, format: RdfFormat) -> Result<Graph, LoadError> {
    load_from_bytes(text.as_bytes(), format)
}

fn subject_term(s: NamedOrBlankNode) -> NodeTerm {
    match s {
        NamedOrBlankNode::NamedNode(n) => NodeTerm::Named(n.into_string()),
        NamedOrBlankNode::BlankNode(b) => NodeTerm::Blank(b.into_string()),
    }
}

fn object_term(o: Term) -> NodeTerm {
    match o {
        Term::NamedNode(n) => NodeTerm::Named(n.into_string()),
        Term::BlankNode(b) => NodeTerm::Blank(b.into_string()),
        Term::Literal(l) => {
            let (value, datatype, language) = l.destruct();
            NodeTerm::Literal {
                value,
                datatype: datatype.map(|d| d.into_string()),
                language,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_three_triple_turtle() {
        let ttl = r#"
            @prefix ex: <http://example/> .
            ex:a ex:p ex:b .
            ex:b ex:p ex:c .
            ex:c ex:p ex:a .
        "#;
        let g = load_from_str(ttl, RdfFormat::Turtle).unwrap();
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.edge_count(), 3);
    }

    #[test]
    fn iri_shared_between_subject_and_object_gets_one_node() {
        let ttl = r#"
            @prefix ex: <http://example/> .
            ex:a ex:p ex:b .
            ex:b ex:p ex:a .
        "#;
        let g = load_from_str(ttl, RdfFormat::Turtle).unwrap();
        assert_eq!(g.node_count(), 2);
        assert_eq!(g.edge_count(), 2);
    }

    #[test]
    fn literal_object_is_its_own_node_variant() {
        let ttl = r#"
            @prefix ex: <http://example/> .
            ex:a ex:label "hello" .
        "#;
        let g = load_from_str(ttl, RdfFormat::Turtle).unwrap();
        assert_eq!(g.node_count(), 2);
        let literal = g
            .nodes
            .iter()
            .find(|n| matches!(n.term, NodeTerm::Literal { .. }))
            .expect("literal node");
        match &literal.term {
            NodeTerm::Literal {
                value, language, ..
            } => {
                assert_eq!(value, "hello");
                assert!(language.is_none());
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn invalid_rdf_returns_err_not_panic() {
        let broken = "this is not turtle at all <<<";
        let result = load_from_str(broken, RdfFormat::Turtle);
        assert!(result.is_err(), "expected LoadError, got {result:?}");
    }

    #[test]
    fn nquads_default_graph_parses() {
        let nq = r#"<http://a> <http://p> <http://b> .
<http://b> <http://p> <http://c> .
"#;
        let g = load_from_str(nq, RdfFormat::NQuads).unwrap();
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.edge_count(), 2);
    }
}
