use std::rc::Rc;

use crate::{construction::Construction, instance::Instance, solution::Solution};

type Heuristic = Box<dyn Fn(&Solution) -> i64>;

pub struct BeamSearch {
    beta: usize,
    heuristic: Heuristic,
}

/// Resource-aware heuristic for the beam (lower is better), in weight units:
///   h(s) = w_mean * sum_l [ penalty * max(0, -slack_l) - lambda * min(slack_l, buffer_l) ] / res_mean_l
pub fn resource_heuristic(inst: &Instance, penalty: f64, lambda: f64, cap: f64) -> Heuristic {
    let k = inst.k;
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
    Box::new(move |s: &Solution| {
        let remaining = (k - s.size()) as f64;
        let h: f64 = s
            .slack()
            .iter()
            .zip(&res_mean)
            .map(|(&x, &rm)| {
                let x = x as f64;
                let reward = x.min(cap * remaining * rm);
                (penalty * (-x).max(0.0) - lambda * reward) / rm
            })
            .sum();
        (w_mean * h).round() as i64
    })
}

impl BeamSearch {
    pub fn new(beta: usize, heuristic: Heuristic) -> Self { BeamSearch { beta, heuristic } }

    /// It is 0 iff the slack is non-negative for every resource (i.e. the tree is feasible).
    fn violation(s: &Solution) -> i64 { s.slack().iter().map(|&x| (-x).max(0)).sum() }

    /// Score to minimize: weight + heuristic
    fn score(&self, s: &Solution) -> i64 { s.weight() as i64 + (self.heuristic)(s) }

    /// One beam step.
    pub fn evolve_frontier(&self, current_frontier: &mut Vec<Solution>) {
        // (score, parent index, edge)
        let mut candidates: Vec<(i64, usize, usize)> = Vec::new();

        for (i, sol) in current_frontier.iter_mut().enumerate() {
            let edges: Vec<usize> = sol.tree_frontier().collect();
            for e in edges {
                let new = sol.add_leaf(e);
                candidates.push((self.score(sol), i, e));
                sol.remove_leaf(new);
            }
        }

        // keep the `beta` best candidates (partial selection, O(#candidates))
        if candidates.len() > self.beta {
            candidates.select_nth_unstable(self.beta - 1);
            candidates.truncate(self.beta);
        }

        *current_frontier = candidates
            .iter()
            .map(|&(_, i, e)| {
                let mut next = current_frontier[i].clone();
                next.add_leaf(e);
                next
            })
            .collect();
    }
}

impl Construction for BeamSearch {
    fn construct(&self, inst: &Rc<Instance>, _rng: &mut impl rand::prelude::Rng) -> Solution {
        let mut frontier: Vec<Solution> = (0..inst.n).into_iter().map(|r| Solution::from_root(inst, r)).collect();
        for _ in 0..inst.k - 1 {
            self.evolve_frontier(&mut frontier);
        }
        // best feasible tree (violation 0) by weight; if none is feasible, the least violating one
        frontier.into_iter().min_by_key(|s| (Self::violation(s), s.weight())).expect("beam search: empty frontier")
    }
}
