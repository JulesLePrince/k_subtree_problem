use rand::Rng;
use std::rc::Rc;

use crate::construction::{Construction, greedy::Greedy};
use crate::instance::Instance;
use crate::localsearch::{
    Neighborhood,
    neighborhoods::{EdgeExchangeNb, LeafSwapNb, NodeSwapNb},
    vnd::vnd,
};
use crate::solution::Solution;

/// GRASP: repeats (randomized greedy + VND) and keeps the best solution.
/// Stopping criterion: a fixed number of iterations.
pub struct Grasp {
    pub greedy: Greedy,    // randomized greedy (alpha > 0)
    pub iterations: usize, // number of iterations
}

impl Construction for Grasp {
    fn construct(&self, inst: &Rc<Instance>, rng: &mut impl Rng) -> Solution {
        let nbs: Vec<Box<dyn Neighborhood>> = vec![Box::new(NodeSwapNb), Box::new(LeafSwapNb), Box::new(EdgeExchangeNb)];
        // complete trees first, then (violation, weight)
        let key = |s: &Solution| (s.size() < inst.k, s.eval());
        let mut best: Option<Solution> = None;
        for _ in 0..self.iterations {
            let mut x = self.greedy.construct(inst, rng);
            vnd(&nbs, &mut x);
            if best.as_ref().is_none_or(|b| key(&x) < key(b)) {
                best = Some(x);
            }
        }
        best.expect("GRASP needs at least one iteration")
    }
}
