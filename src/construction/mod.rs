pub mod beamsearch;
pub mod greedy;
use rand::Rng;
use std::rc::Rc;

use crate::instance::Instance;
use crate::solution::Solution;

pub trait Construction {
    fn construct(&self, inst: &Rc<Instance>, rng: &mut impl Rng) -> Solution;
}
