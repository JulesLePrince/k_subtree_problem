use rand::{Rng, RngExt};

use crate::{
    localsearch::{Neighborhood, shake},
    solution::{Eval, Solution},
};

/// Simulated annealing with geometric cooling.
/// - equilibrium: `iters_per_node * k` moves at each temperature (scales with the tree size)
/// - cooling: T <- cooling * T
/// - stopping criterion: 2 / (1 - cooling) iterations (temperature levels) in a row without improving
///   the best solution (about the number of iterations needed to divide T by 10)
pub struct SimulatedAnnealing {
    pub t_init: f64,
    pub cooling: f64,          // in (0, 1)
    pub iters_per_node: usize, // moves per temperature = iters_per_node * k
    pub penalty: f64,          // f(x) = weight + penalty * violation
}

impl SimulatedAnnealing {
    fn f(&self, ev: Eval) -> f64 { ev.weight as f64 + self.penalty * ev.violation as f64 }

    /// Runs from `initial` and returns the best solution found (by (violation, weight)).
    pub fn run(&self, nbs: &[Box<dyn Neighborhood>], initial: &Solution, rng: &mut impl Rng) -> Solution {
        let mut x = initial.clone();
        let mut best = initial.clone();
        let mut best_eval = initial.eval();
        // x is the best solution but `best` is not up to date: copied only when x leaves it,
        // since a copy costs O(n + |E|)
        let mut x_is_best = false;
        let mut t = self.t_init;
        let iters_per_temp = self.iters_per_node * initial.size();
        let max_stall = (2.0 / (1.0 - self.cooling)).ceil() as usize;
        let mut stall = 0; // iterations in a row without improving the best solution
        while stall < max_stall {
            stall += 1;
            for _ in 0..iters_per_temp {
                // random neighbour in a random neighbourhood
                let nb = nbs[rng.random_range(0..nbs.len())].as_ref();
                let Some(mv) = shake(nb, &x, rng) else { continue };
                let after = x.eval_after(mv);
                let delta = self.f(after) - self.f(x.eval());
                if delta < 0.0 || rng.random::<f64>() < (-delta / t).exp() {
                    if after < best_eval {
                        best_eval = after;
                        x_is_best = true;
                        stall = 0;
                    } else if x_is_best {
                        best = x.clone();
                        x_is_best = false;
                    }
                    x.apply(mv);
                }
            }
            t *= self.cooling;
        }
        if x_is_best { x } else { best }
    }
}
