use rand::{Rng, RngExt};
use std::rc::Rc;

use super::Construction;
use crate::instance::Instance;
use crate::solution::Solution;

/// Greedy construction growing a tree leaf by leaf from each of the `n_roots`
/// most promising roots, keeping the best tree.
/// - `alpha == 0`: deterministic, each step adds the best candidate.
/// - `alpha > 0`: randomized, each step picks at random from the RCL.
pub struct Greedy {
    pub lambda: f64,    // weight vs resource trade-off
    pub n_roots: usize, // number of roots tried
    pub alpha: f64,     // degree of randomization: 0 = greedy, 1 = uniform
}

/// A candidate edge: (would violate a resource, greedy score, edge id).
type Candidate = (bool, f64, usize);

impl Greedy {
    /// True if adding `e` (bringing in `new` node) would make some slack negative.
    fn violates(&self, sol: &Solution, e: usize, new: usize) -> bool {
        let inst = sol.instance();
        let node_res = inst.node_res(new);
        let edge_res = inst.edge_res(e);
        (0..inst.m).any(|l| sol.slack()[l] + node_res[l] as i64 - (edge_res[l] as i64) < 0)
    }

    /// Greedy score of adding edge `e`, `new` being its endpoint outside the tree.
    /// Lower is better.
    fn score(&self, inst: &Instance, w_mean: f64, res_mean: &[f64], e: usize, new: usize) -> f64 {
        let cost = inst.weight(e) as f64 / w_mean;

        let node_res = inst.node_res(new);
        let edge_res = inst.edge_res(e);
        let mut gain = 0.0;
        for l in 0..inst.m {
            gain += (node_res[l] as f64 - edge_res[l] as f64) / res_mean[l];
        }

        cost - self.lambda * gain
    }

    /// The `n_roots` most promising roots.
    fn select_roots(&self, inst: &Instance, w_mean: f64, res_mean: &[f64]) -> Vec<usize> {
        // lower is better
        let root_score = |r: usize| {
            let node_res = inst.node_res(r);
            let own: f64 = (0..inst.m).map(|l| node_res[l] as f64 / res_mean[l]).sum();
            let first = inst
                .neighbours(r)
                .iter()
                .map(|&(v, e)| self.score(inst, w_mean, res_mean, e, v))
                .fold(f64::INFINITY, f64::min); // isolated node: +inf, ranked last
            first - self.lambda * own
        };

        let mut roots: Vec<(f64, usize)> = (0..inst.n).map(|r| (root_score(r), r)).collect();
        roots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        roots.into_iter().take(self.n_roots).map(|(_, r)| r).collect()
    }

    /// Grows a tree from `root` until k nodes or the frontier is empty.
    /// `pick` chooses the edge to add among the (non-empty) candidates.
    fn grow(
        &self,
        inst: &Rc<Instance>,
        w_mean: f64,
        res_mean: &[f64],
        root: usize,
        mut pick: impl FnMut(&[Candidate]) -> usize,
    ) -> Solution {
        let mut sol = Solution::from_root(inst, root);
        let mut frontier: Vec<usize> = vec![]; // candidate edge ids
        let mut candidates: Vec<Candidate> = vec![];

        for &(_, e) in inst.neighbours(root) {
            frontier.push(e);
        }

        while sol.size() < inst.k {
            // Drop edges whose both endpoints are already in the tree
            frontier.retain(|&e| {
                let edge = inst.edge(e);
                !(sol.contains_node(edge.u) && sol.contains_node(edge.v))
            });

            // Empty frontier: the root's component has fewer than k nodes
            if frontier.is_empty() {
                break;
            }

            candidates.clear();
            candidates.extend(frontier.iter().map(|&e| {
                let edge = inst.edge(e);
                let new = if sol.contains_node(edge.u) { edge.v } else { edge.u };
                (self.violates(&sol, e, new), self.score(inst, w_mean, res_mean, e, new), e)
            }));

            let new = sol.add_leaf(pick(&candidates));

            for &(u, e) in inst.neighbours(new) {
                if !sol.contains_node(u) {
                    frontier.push(e);
                }
            }
        }

        sol
    }
}

/// Candidate minimizing (violates, score), ties broken by edge id.
fn best_candidate(candidates: &[Candidate]) -> usize {
    candidates
        .iter()
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)))
        .expect("pick called with no candidate")
        .2
}

/// Random candidate from the RCL: score <= c_min + alpha (c_max − c_min).
/// The RCL is built within the non-violating candidates if there are any,
fn rcl_candidate(candidates: &[Candidate], alpha: f64, rng: &mut impl Rng) -> usize {
    let safe = candidates.iter().any(|c| !c.0);
    let class = || candidates.iter().filter(move |c| c.0 != safe);

    let c_min = class().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let c_max = class().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
    let threshold = c_min + alpha * (c_max - c_min);

    let rcl: Vec<usize> = class().filter(|c| c.1 <= threshold).map(|c| c.2).collect();
    rcl[rng.random_range(0..rcl.len())]
}

impl Construction for Greedy {
    fn construct(&self, inst: &Rc<Instance>, rng: &mut impl Rng) -> Solution {
        // Normalisation: mean edge weight and mean edge use of each resource
        let w_mean = inst.edges.iter().map(|e| e.w as f64).sum::<f64>() / inst.e as f64;
        let mut res_mean = vec![0.0; inst.m];
        for e in 0..inst.e {
            for (l, &r) in inst.edge_res(e).iter().enumerate() {
                res_mean[l] += r as f64;
            }
        }
        for r in &mut res_mean {
            *r = (*r / inst.e as f64).max(1.0); // avoid dividing by 0
        }

        // Grow from each promising root, keep complete feasible trees first, then lowest weight
        let key = |s: &Solution| (s.size() < inst.k, !s.is_feasible(), s.weight());
        self.select_roots(inst, w_mean, &res_mean)
            .into_iter()
            .map(|r| {
                if self.alpha > 0.0 {
                    self.grow(inst, w_mean, &res_mean, r, |c| rcl_candidate(c, self.alpha, rng))
                } else {
                    self.grow(inst, w_mean, &res_mean, r, best_candidate)
                }
            })
            .min_by_key(key)
            .expect("n_roots must be at least 1")
    }
}
