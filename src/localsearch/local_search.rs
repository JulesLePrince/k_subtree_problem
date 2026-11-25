use crate::{
    localsearch::{Neighborhood, best_improvement},
    solution::Solution,
};

/// Applies improving moves of `nb`, chosen by `step`, until `sol` is a local optimum.
pub fn local_search(nb: &impl Neighborhood, sol: &mut Solution) {
    while let Some(mv) = best_improvement(nb, sol) {
        sol.apply(mv);
    }
}
