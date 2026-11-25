use crate::{
    localsearch::{Neighborhood, best_improvement},
    solution::Solution,
};

pub fn vnd(nbs: &[Box<dyn Neighborhood>], sol: &mut Solution) {
    let mut l = 0;
    while l < nbs.len() {
        match best_improvement(nbs[l].as_ref(), sol) {
            Some(mv) => {
                sol.apply(mv);
                l = 0;
            }
            None => l += 1,
        }
    }
}
