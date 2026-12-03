pub mod local_search;
pub mod neighborhoods;
pub mod vnd;

use crate::solution::Solution;
use rand::Rng;
use rand::seq::IteratorRandom;

#[derive(Clone, Copy)]
pub enum Move {
    LeafSwap { leaf: usize, add_edge: usize },
    EdgeExchange { remove: usize, insert: usize },
    /// Replace tree node `old` (tree degree 2, tree neighbours a and b) by `new` (outside),
    /// with `add_a` = (a, new) and `add_b` = (new, b).
    NodeSwap { old: usize, new: usize, add_a: usize, add_b: usize },
}

pub trait Neighborhood {
    fn moves<'a>(&'a self, sol: &'a Solution) -> Box<dyn Iterator<Item = Move> + 'a>;

    /// A random candidate move, possibly invalid (checked by `Solution::is_valid`); None if the draw failed.
    /// Default: uniform over `moves` (always valid, but enumerates the whole neighbourhood).
    fn random_candidate(&self, sol: &Solution, rng: &mut dyn Rng) -> Option<Move> { self.moves(sol).choose(rng) }
}

pub fn first_improvement(nb: &dyn Neighborhood, sol: &Solution) -> Option<Move> {
    let current = sol.eval();
    nb.moves(sol).find(|&mv| sol.eval_after(mv) < current)
}

pub fn best_improvement(nb: &dyn Neighborhood, sol: &Solution) -> Option<Move> {
    let current = sol.eval();
    nb.moves(sol)
        .map(|mv| (sol.eval_after(mv), mv))
        .filter(|&(ev, _)| ev < current)
        .min_by_key(|&(ev, _)| ev)
        .map(|(_, mv)| mv)
}

const MAX_TRIES: usize = 100;

/// A random valid move of `nb` from `sol`, by rejection sampling on `random_candidate`.
/// None if no valid move was drawn after `MAX_TRIES` tries.
pub fn shake(nb: &dyn Neighborhood, sol: &Solution, rng: &mut impl Rng) -> Option<Move> {
    (0..MAX_TRIES).find_map(|_| nb.random_candidate(sol, rng).filter(|&mv| sol.is_valid(mv)))
}
