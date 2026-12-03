use std::rc::Rc;

use crate::{construction::Construction, instance::Instance, solution::Solution};

type Heuristic = Box<dyn Fn(&Solution) -> i64>;

pub struct BeamSearch {
    beta: usize,
    heuristic: Heuristic,
}

/// Penalizes violated resources (lower is better), in weight units:
///   h(s) = 10 * w_mean * sum_l max(0, -slack_l) / res_mean_l
pub fn resource_heuristic(inst: &Instance) -> Heuristic {
    const PENALTY: f64 = 10.0;
    let (w_mean, res_mean) = inst.means();
    Box::new(move |s: &Solution| {
        let h: f64 = s.slack().iter().zip(&res_mean).map(|(&x, &rm)| (-x).max(0) as f64 / rm).sum();
        (PENALTY * w_mean * h).round() as i64
    })
}

impl BeamSearch {
    pub fn new(beta: usize, heuristic: Heuristic) -> Self { BeamSearch { beta, heuristic } }

    /// 0 when the tree is feasible
    fn violation(s: &Solution) -> i64 { s.slack().iter().map(|&x| (-x).max(0)).sum() }

    // lower is better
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

        // keep the beta best (no need to sort everything)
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
        // lightest feasible tree, or the least infeasible one if there is none
        frontier.into_iter().min_by_key(|s| (Self::violation(s), s.weight())).expect("beam search: empty frontier")
    }
}
