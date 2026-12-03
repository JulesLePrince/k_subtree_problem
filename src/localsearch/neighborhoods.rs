use rand::{Rng, RngExt};

use crate::{
    instance::Edge,
    localsearch::{Move, Neighborhood},
    solution::Solution,
};

/// Replace a tree node `u` of tree degree 2 (tree neighbours a, b) by an outside node `v`
/// adjacent to both a and b: edges (a,u), (u,b) become (a,v), (v,b).
pub struct NodeSwapNb;
impl NodeSwapNb {
    /// The edge between `v` and `b`, if any. Cost: O(deg(v)).
    fn edge_to(sol: &Solution, v: usize, b: usize) -> Option<usize> {
        sol.instance().neighbours(v).iter().find(|&&(y, _)| y == b).map(|&(_, e)| e)
    }
}
impl Neighborhood for NodeSwapNb {
    fn moves<'a>(&'a self, sol: &'a Solution) -> Box<dyn Iterator<Item = Move> + 'a> {
        let inst = sol.instance();
        let mut out = Vec::new();
        for &u in sol.nodes() {
            if sol.tree_deg(u) != 2 {
                continue;
            }
            let mut nbrs = sol.tree_neighbours(u).map(|(y, _)| y);
            let (a, b) = (nbrs.next().unwrap(), nbrs.next().unwrap());
            for &(v, add_a) in inst.neighbours(a) {
                if !sol.contains_node(v) {
                    if let Some(add_b) = Self::edge_to(sol, v, b) {
                        out.push(Move::NodeSwap { old: u, new: v, add_a, add_b });
                    }
                }
            }
        }
        Box::new(out.into_iter())
    }

    /// Random tree node (kept if of tree degree 2) and random outside neighbour of one of its
    /// tree neighbours (kept if also adjacent to the other one).
    fn random_candidate(&self, sol: &Solution, rng: &mut dyn Rng) -> Option<Move> {
        let nodes = sol.nodes();
        let u = nodes[rng.random_range(0..nodes.len())];
        if sol.tree_deg(u) != 2 {
            return None;
        }
        let mut nbrs = sol.tree_neighbours(u).map(|(y, _)| y);
        let (a, b) = (nbrs.next().unwrap(), nbrs.next().unwrap());
        let a_nbrs = sol.instance().neighbours(a);
        let (v, add_a) = a_nbrs[rng.random_range(0..a_nbrs.len())];
        if sol.contains_node(v) {
            return None;
        }
        let add_b = Self::edge_to(sol, v, b)?;
        Some(Move::NodeSwap { old: u, new: v, add_a, add_b })
    }
}

/// Remove a leaf `x` (and its edge), add a crossing edge not incident to `x`.
pub struct LeafSwapNb;
impl Neighborhood for LeafSwapNb {
    fn moves<'a>(&'a self, sol: &'a Solution) -> Box<dyn Iterator<Item = Move> + 'a> {
        let leaves: Vec<usize> = sol.nodes().iter().copied().filter(|&v| sol.tree_deg(v) == 1).collect();
        let frontier: Vec<usize> = sol.tree_frontier().collect();
        let inst = sol.instance();
        let mut out = Vec::new();
        for &x in &leaves {
            for &e in &frontier {
                let Edge { u, v, .. } = *inst.edge(e);
                if u != x && v != x {
                    out.push(Move::LeafSwap { leaf: x, add_edge: e });
                }
            }
        }
        Box::new(out.into_iter())
    }

    /// Random leaf (if the drawn node is one) and random edge leaving a random tree node.
    fn random_candidate(&self, sol: &Solution, rng: &mut dyn Rng) -> Option<Move> {
        let nodes = sol.nodes();
        if nodes.len() < 2 {
            return None;
        }
        let leaf = nodes[rng.random_range(0..nodes.len())];
        let nbrs = sol.instance().neighbours(nodes[rng.random_range(0..nodes.len())]);
        let (_, add_edge) = nbrs[rng.random_range(0..nbrs.len())];
        Some(Move::LeafSwap { leaf, add_edge })
    }
}

/// Same node set: remove tree edge f, insert a non-tree edge reconnecting the two parts.
pub struct EdgeExchangeNb;
impl Neighborhood for EdgeExchangeNb {
    fn moves<'a>(&'a self, sol: &'a Solution) -> Box<dyn Iterator<Item = Move> + 'a> {
        let inst = sol.instance();
        let mut out = Vec::new();
        let mut side = vec![false; inst.n];
        for &f in sol.edges() {
            // mark the component of f.u in tree minus f
            let Edge { u: a, .. } = *inst.edge(f);
            let mut stack = vec![a];
            let mut marked = vec![a];
            side[a] = true;
            while let Some(x) = stack.pop() {
                for &(y, e) in inst.neighbours(x) {
                    if e != f && sol.contains_edge(e) && !side[y] {
                        side[y] = true;
                        marked.push(y);
                        stack.push(y);
                    }
                }
            }
            for &x in &marked {
                for &(y, e) in inst.neighbours(x) {
                    if e != f && !sol.contains_edge(e) && sol.contains_node(y) && !side[y] {
                        out.push(Move::EdgeExchange { remove: f, insert: e });
                    }
                }
            }
            for &x in &marked {
                side[x] = false;
            }
        }
        Box::new(out.into_iter())
    }

    /// Random non-tree edge (u, v) inside the tree, and random tree edge on the path u -> v
    /// (removing it reconnects the tree, so the candidate is always valid when drawn).
    fn random_candidate(&self, sol: &Solution, rng: &mut dyn Rng) -> Option<Move> {
        let nodes = sol.nodes();
        let u = nodes[rng.random_range(0..nodes.len())];
        let nbrs = sol.instance().neighbours(u);
        if nbrs.is_empty() {
            return None;
        }
        let (v, insert) = nbrs[rng.random_range(0..nbrs.len())];
        if !sol.contains_node(v) || sol.contains_edge(insert) {
            return None;
        }
        let path = sol.tree_path(u, v);
        Some(Move::EdgeExchange { remove: path[rng.random_range(0..path.len())], insert })
    }
}
