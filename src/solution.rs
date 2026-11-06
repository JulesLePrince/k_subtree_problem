use crate::instance::*;
use crate::sparse_set::SparseSet;
use std::rc::Rc;

/// A `Solution` can be invalid : Resource constraints may be violated (slack < 0).
/// It respects these constraints :
/// - tree structure
 #[derive(Clone)]
pub struct Solution {
    instance: Rc<Instance>,
    in_nodes: SparseSet, // Which nodes are part of the solution
    in_edges: SparseSet, // Which edges are part of the solution
    tree_deg: Vec<usize>, // number of tree edges at v (0 if v not in tree)
    weight: u64, // sum (w_e) over selected edges
    slack: Vec<i64>, // slack[l] = (sum ressource nodes) − (sum ressource edges), < 0 = violated
}

impl Solution {
    pub fn create_empty(instance: &Rc<Instance>) -> Self {
        Self {
            instance: Rc::clone(instance),
            in_nodes: SparseSet::new(instance.n),
            in_edges: SparseSet::new(instance.e),
            tree_deg: vec![0; instance.n],
            weight: 0,
            slack: vec![0; instance.m]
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
        debug_assert!(
            self.tree_deg[x] == 1,
            "{x} must be a leaf node of the tree"
        );

        let e = self.instance.neighbours(x)
            .iter()
            .map(|&(_, e)| e)
            .find(|&e| self.in_edges.contains(e))
            .expect("remove_leaf: leaf has no tree edge");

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

        return e
    }
}
