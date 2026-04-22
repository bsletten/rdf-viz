use rdf_core::{Graph, NodeTerm};
use render::{EdgeInstance, NodeInstance};

const NODE_RADIUS: f32 = 12.0;
const EDGE_COLOR: [f32; 4] = [0.55, 0.55, 0.60, 0.7];
const LITERAL_COLOR: [f32; 4] = [0.45, 0.75, 0.95, 1.0];

/// Lay nodes out on a circle with radius scaled by `sqrt(count)`.
pub fn layout_circle(count: usize) -> Vec<[f32; 2]> {
    if count == 0 {
        return Vec::new();
    }
    let radius = 100.0 + 18.0 * (count as f32).sqrt();
    (0..count)
        .map(|i| {
            let theta = i as f32 / count as f32 * std::f32::consts::TAU;
            [theta.cos() * radius, theta.sin() * radius]
        })
        .collect()
}

pub fn build_node_instances(graph: &Graph, positions: &[[f32; 2]]) -> Vec<NodeInstance> {
    graph
        .nodes
        .iter()
        .zip(positions.iter())
        .map(|(node, &position)| NodeInstance {
            position,
            radius: NODE_RADIUS,
            color: node_color(&node.term),
        })
        .collect()
}

pub fn build_edge_instances(graph: &Graph, positions: &[[f32; 2]]) -> Vec<EdgeInstance> {
    graph
        .edges
        .iter()
        .filter_map(|e| {
            let source = *positions.get(e.source as usize)?;
            let target = *positions.get(e.target as usize)?;
            Some(EdgeInstance {
                source,
                target,
                color: EDGE_COLOR,
            })
        })
        .collect()
}

fn node_color(term: &NodeTerm) -> [f32; 4] {
    match term {
        NodeTerm::Literal { .. } => LITERAL_COLOR,
        NodeTerm::Named(s) | NodeTerm::Blank(s) => {
            let hue = hash_hue(s);
            let (r, g, b) = hsv_to_rgb(hue, 0.55, 0.9);
            [r, g, b, 1.0]
        }
    }
}

fn hash_hue(key: &str) -> f32 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    (h.finish() % 1024) as f32 / 1024.0
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}
