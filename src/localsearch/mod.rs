pub mod local_search;
pub mod vnd;

use crate::solution::Solution;
use rand::Rng;
use rand::seq::IteratorRandom;

#[derive(Clone, Copy)]
pub enum Move {
    LeafSwap { leaf: usize, add_edge: usize },
    EdgeExchange { remove: usize, insert: usize },
}

pub trait Neighborhood {
    fn moves<'a>(&'a self, sol: &'a Solution) -> Box<dyn Iterator<Item = Move> + 'a>;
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

/// A uniformly random move of `nb` from `sol`. None if the neighbourhood is empty.
pub fn shake(nb: &dyn Neighborhood, sol: &Solution, rng: &mut impl Rng) -> Option<Move> { nb.moves(sol).choose(rng) }
