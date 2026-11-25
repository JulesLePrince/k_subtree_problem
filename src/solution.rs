use crate::instance::*;
use crate::localsearch::Move;
use crate::sparse_set::SparseSet;

use std::io::{self, Write};
use std::rc::Rc;

/// Quality of a solution. Lower is better.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Eval {
    pub violation: i64, // sum over l of max(0, -slack_l); 0 = feasible
    pub weight: i64,    // sum of edge weights
}

/// A `Solution` can be incomplete or invalid: Resource constraints may be violated (slack < 0).
/// It respects these constraints :
/// - tree structure
#[derive(Clone)]
pub struct Solution {
    instance: Rc<Instance>,
    in_nodes: SparseSet,  // Which nodes are part of the solution
    in_edges: SparseSet,  // Which edges are part of the solution
    tree_deg: Vec<usize>, // number of tree edges at v (0 if v not in tree)
    weight: u64,          // sum (w_e) over selected edges
    slack: Vec<i64>,      // slack[l] = (sum ressource nodes) − (sum ressource edges), < 0 = violated
}

impl Solution {
    pub fn create_empty(instance: &Rc<Instance>) -> Self {
        Self {
            instance: Rc::clone(instance),
            in_nodes: SparseSet::new(instance.n),
            in_edges: SparseSet::new(instance.e),
            tree_deg: vec![0; instance.n],
            weight: 0,
            slack: vec![0; instance.m],
        }
    }

    pub fn from_root(instance: &Rc<Instance>, root: usize) -> Self {
        let mut sol = Self::create_empty(instance);
        sol.in_nodes.insert(root);
        for (s, &r) in sol.slack.iter_mut().zip(instance.node_res(root)) {
            *s = r as i64;
        }
        sol
    }

    /// Adds edge `e` and its endpoint that is not yet in the tree.
    /// Precondition: exactly one endpoint of `e` is in the tree.
    /// Returns the newly added node.
    pub fn add_leaf(&mut self, e: usize) -> usize {
        let Edge { u, v, w } = *self.instance.edge(e);

        debug_assert!(
            self.in_nodes.contains(u) != self.in_nodes.contains(v),
            "add_leaf: edge {e} = ({u}, {v}) must have exactly one endpoint in the tree"
        );

        let new = if self.in_nodes.contains(u) { v } else { u };
        self.in_nodes.insert(new);
        self.in_edges.insert(e);
        self.tree_deg[u] += 1;
        self.tree_deg[v] += 1;
        self.weight += w;

        let node_res = self.instance.node_res(new);
        let edge_res = self.instance.edge_res(e);

        for l in 0..self.instance.m {
            self.slack[l] += node_res[l] as i64;
            self.slack[l] -= edge_res[l] as i64;
        }
        new
    }

    /// Removes leaf `x` together with its unique tree edge.
    /// Precondition: `x` is in the tree and tree_deg\[x\] == 1.
    /// Returns the removed edge.
    pub fn remove_leaf(&mut self, x: usize) -> usize {
        let e = self.leaf_edge(x);
        let Edge { u, v, w } = *self.instance.edge(e);

        let y = if u == x { v } else { u };
        self.in_nodes.remove(x);
        self.in_edges.remove(e);
        self.tree_deg[x] = 0;
        self.tree_deg[y] -= 1;
        self.weight -= w;

        let node_res = self.instance.node_res(x);
        let edge_res = self.instance.edge_res(e);

        for l in 0..self.instance.m {
            self.slack[l] -= node_res[l] as i64;
            self.slack[l] += edge_res[l] as i64;
        }

        return e;
    }

    pub fn instance(&self) -> &Instance { &self.instance }
    pub fn weight(&self) -> u64 { self.weight }
    pub fn slack(&self) -> &[i64] { &self.slack }
    pub fn size(&self) -> usize { self.in_nodes.len() }
    pub fn nodes(&self) -> &[usize] { self.in_nodes.as_slice() }
    pub fn edges(&self) -> &[usize] { self.in_edges.as_slice() }
    pub fn contains_node(&self, v: usize) -> bool { self.in_nodes.contains(v) }
    pub fn contains_edge(&self, e: usize) -> bool { self.in_edges.contains(e) }
    pub fn tree_deg(&self, v: usize) -> usize { self.tree_deg[v] }

    /// Replaces tree edge `remove` by edge `insert`; the node set does not change.
    /// Precondition: both endpoints of `insert` are in the tree and `insert` reconnects
    /// the two parts obtained by removing `remove` (otherwise the result is not a tree).
    pub fn swap_edge(&mut self, remove: usize, insert: usize) {
        debug_assert!(self.in_edges.contains(remove), "swap_edge: {remove} is not a tree edge");
        debug_assert!(!self.in_edges.contains(insert), "swap_edge: {insert} is already a tree edge");

        let Edge { u: a, v: b, w: w_out } = *self.instance.edge(remove);
        let Edge { u: c, v: d, w: w_in } = *self.instance.edge(insert);
        debug_assert!(self.in_nodes.contains(c) && self.in_nodes.contains(d));

        self.in_edges.remove(remove);
        self.in_edges.insert(insert);
        self.tree_deg[a] -= 1;
        self.tree_deg[b] -= 1;
        self.tree_deg[c] += 1;
        self.tree_deg[d] += 1;
        self.weight = self.weight - w_out + w_in;

        let r_out = self.instance.edge_res(remove);
        let r_in = self.instance.edge_res(insert);
        for l in 0..self.instance.m {
            self.slack[l] += r_out[l] as i64 - r_in[l] as i64;
        }
    }

    /// Apply a move
    pub fn apply(&mut self, mv: Move) {
        match mv {
            Move::LeafSwap { leaf, add_edge } => {
                self.remove_leaf(leaf);
                self.add_leaf(add_edge); // add_leaf takes the edge; the new node is deduced
            }
            Move::EdgeExchange { remove, insert } => self.swap_edge(remove, insert),
        }
    }

    /// Evaluation of the current solution: (violation, weight), lower is better.
    pub fn eval(&self) -> Eval {
        Eval { violation: self.slack.iter().map(|&s| (-s).max(0)).sum(), weight: self.weight as i64 }
    }

    /// Evaluation of the solution after `mv`, computed by delta in O(m)
    /// (plus O(deg(leaf)) to find the leaf's edge for a `LeafSwap`), without modifying `self`.
    /// Same preconditions as `apply`; `eval()` after `apply(mv)` must give the same value.
    pub fn eval_after(&self, mv: Move) -> Eval {
        let inst = &self.instance;
        let deficit = |s: i64| (-s).max(0); // violated amount of one resource
        match mv {
            Move::LeafSwap { leaf, add_edge } => {
                // remove `leaf` and its edge `f`, add `add_edge` and its new endpoint `y`
                let f = self.leaf_edge(leaf);
                let Edge { u, v, w: w_add } = *inst.edge(add_edge);
                debug_assert!(u != leaf && v != leaf, "eval_after: add_edge must not touch the removed leaf");
                let y = if self.in_nodes.contains(u) { v } else { u };
                let (r_x, r_f, r_y, r_add) =
                    (inst.node_res(leaf), inst.edge_res(f), inst.node_res(y), inst.edge_res(add_edge));
                let violation = (0..inst.m)
                    .map(|l| deficit(self.slack[l] - r_x[l] as i64 + r_f[l] as i64 + r_y[l] as i64 - r_add[l] as i64))
                    .sum();
                Eval { violation, weight: self.weight as i64 - inst.weight(f) as i64 + w_add as i64 }
            }
            Move::EdgeExchange { remove, insert } => {
                let (r_out, r_in) = (inst.edge_res(remove), inst.edge_res(insert));
                let violation = (0..inst.m).map(|l| deficit(self.slack[l] + r_out[l] as i64 - r_in[l] as i64)).sum();
                Eval { violation, weight: self.weight as i64 - inst.weight(remove) as i64 + inst.weight(insert) as i64 }
            }
        }
    }

    /// The unique tree edge of leaf `x`. Precondition: tree_deg\[x\] == 1.
    fn leaf_edge(&self, x: usize) -> usize {
        debug_assert!(self.tree_deg[x] == 1, "{x} must be a leaf node of the tree");
        self.instance
            .neighbours(x)
            .iter()
            .map(|&(_, e)| e)
            .find(|&e| self.in_edges.contains(e))
            .expect("leaf_edge: leaf has no tree edge")
    }

    /// Nodes of the instance that are not in the tree.
    pub fn nodes_out(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.instance.n).filter(move |&v| !self.in_nodes.contains(v))
    }

    /// Edges of the instance that are not in the tree.
    pub fn edges_out(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.instance.e).filter(move |&e| !self.in_edges.contains(e))
    }

    /// Edges crossing the cut (tree, rest): exactly one endpoint in the tree,
    /// i.e. the edges that `add_leaf` accepts. Each such edge is yielded once.
    /// Cost: O(sum of degrees of the tree nodes) instead of O(|E|).
    pub fn tree_frontier(&self) -> impl Iterator<Item = usize> + '_ {
        self.in_nodes.as_slice().iter().flat_map(move |&v| {
            self.instance.neighbours(v).iter().filter(move |&&(w, _)| !self.in_nodes.contains(w)).map(|&(_, e)| e)
        })
    }

    pub fn is_feasible(&self) -> bool {
        for l in 0..self.instance.m {
            if self.slack[l] < 0 {
                return false;
            }
        }
        true
    }

    /// Writes the solution in the required format: the instance name,
    /// then one line "u v" per selected edge (1-based node ids).
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "{}", self.instance.name)?;
        for &e in self.in_edges.as_slice() {
            let Edge { u, v, .. } = *self.instance.edge(e);
            writeln!(out, "{} {}", u + 1, v + 1)?;
        }
        Ok(())
    }
}
