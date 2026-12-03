//! Runs one method on one instance and saves the solution as `<out_dir>/<instance name>.txt`.
//! Usage: cargo run --release -- <method> <instance file> <out_dir> [parameters...]
//!   greedy  [n_roots=10]
//!   rgreedy [alpha=0.05] [runs=10]
//!   beam    [beta=25]
//!   ls      [neighborhood=leaf]          (node | leaf | edge), starts from the greedy
//!   vnd                                  starts from the greedy
//!   grasp   [alpha=0.05] [iterations=10]
//!   sa      [cooling=0.95] [iters_per_node=5], starts from the greedy

use std::{env, fs, fs::File, io::BufWriter, path::Path, rc::Rc};

use k_subtree_problem::{
    construction::{
        Construction,
        beamsearch::{BeamSearch, resource_heuristic},
        grasp::Grasp,
        greedy::Greedy,
    },
    instance::Instance,
    localsearch::{
        Neighborhood,
        local_search::local_search,
        neighborhoods::{EdgeExchangeNb, LeafSwapNb, NodeSwapNb},
        simulated_annealing::SimulatedAnnealing,
        vnd::vnd,
    },
    solution::Solution,
};

// ---------- helpers ----------

fn load(input: &Path) -> Rc<Instance> { Rc::new(Instance::parse(input).expect("cannot read instance")) }

fn save(sol: &Solution, out_dir: &Path) {
    fs::create_dir_all(out_dir).expect("cannot create output folder");
    let path = out_dir.join(format!("{}.txt", sol.instance().name));
    sol.write(&mut BufWriter::new(File::create(&path).expect("cannot create solution file"))).expect("write error");
    println!("{}: weight {}, feasible {}", path.display(), sol.weight(), sol.is_feasible());
}

fn greedy_solution(inst: &Rc<Instance>) -> Solution {
    Greedy { lambda: 1.0, n_roots: 10, alpha: 0.0 }.construct(inst, &mut rand::rng())
}

fn all_neighborhoods() -> Vec<Box<dyn Neighborhood>> {
    vec![Box::new(NodeSwapNb), Box::new(LeafSwapNb), Box::new(EdgeExchangeNb)]
}

// ---------- one function per method ----------

/// Deterministic greedy.
fn run_greedy(input: &Path, out_dir: &Path, n_roots: usize) {
    let inst = load(input);
    let sol = Greedy { lambda: 1.0, n_roots, alpha: 0.0 }.construct(&inst, &mut rand::rng());
    save(&sol, out_dir);
}

/// Randomized greedy: best of `runs` runs.
fn run_randomized_greedy(input: &Path, out_dir: &Path, alpha: f64, runs: usize) {
    let inst = load(input);
    let greedy = Greedy { lambda: 1.0, n_roots: 10, alpha };
    let mut rng = rand::rng();
    // complete trees first, then (violation, weight)
    let sol = (0..runs).map(|_| greedy.construct(&inst, &mut rng)).min_by_key(|s| (s.size() < inst.k, s.eval())).unwrap();
    save(&sol, out_dir);
}

/// Beam search.
fn run_beam_search(input: &Path, out_dir: &Path, beta: usize) {
    let inst = load(input);
    let sol = BeamSearch::new(beta, resource_heuristic(&inst)).construct(&inst, &mut rand::rng());
    save(&sol, out_dir);
}

/// Greedy + local search (best improvement) in one neighbourhood: "node", "leaf" or "edge".
fn run_local_search(input: &Path, out_dir: &Path, neighborhood: &str) {
    let inst = load(input);
    let mut sol = greedy_solution(&inst);
    match neighborhood {
        "node" => local_search(&NodeSwapNb, &mut sol),
        "leaf" => local_search(&LeafSwapNb, &mut sol),
        "edge" => local_search(&EdgeExchangeNb, &mut sol),
        _ => panic!("neighborhood must be node, leaf or edge"),
    }
    save(&sol, out_dir);
}

/// Greedy + VND (node swap, leaf swap, edge exchange).
fn run_vnd(input: &Path, out_dir: &Path) {
    let inst = load(input);
    let mut sol = greedy_solution(&inst);
    vnd(&all_neighborhoods(), &mut sol);
    save(&sol, out_dir);
}

/// GRASP: `iterations` x (randomized greedy + VND).
fn run_grasp(input: &Path, out_dir: &Path, alpha: f64, iterations: usize) {
    let inst = load(input);
    let greedy = Greedy { lambda: 1.0, n_roots: 10, alpha };
    let sol = Grasp { greedy, iterations }.construct(&inst, &mut rand::rng());
    save(&sol, out_dir);
}

/// Greedy + simulated annealing (T_init = mean edge weight).
fn run_simulated_annealing(input: &Path, out_dir: &Path, cooling: f64, iters_per_node: usize) {
    let inst = load(input);
    let (w_mean, _) = inst.means();
    let sa = SimulatedAnnealing { t_init: w_mean, cooling, iters_per_node, penalty: 10.0 * w_mean };
    let sol = sa.run(&all_neighborhoods(), &greedy_solution(&inst), &mut rand::rng());
    save(&sol, out_dir);
}

// ---------- command line ----------

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: {} <greedy|rgreedy|beam|ls|vnd|grasp|sa> <instance file> <out_dir> [parameters...]", args[0]);
        std::process::exit(1);
    }
    let (method, input, out_dir) = (args[1].as_str(), Path::new(&args[2]), Path::new(&args[3]));
        // i-th optional parameter, or `default`
    let param = |i: usize, default: &str| args.get(4 + i).cloned().unwrap_or(default.to_string());

    match method {
        "greedy" => run_greedy(input, out_dir, param(0, "10").parse().unwrap()),
        "rgreedy" => run_randomized_greedy(input, out_dir, param(0, "0.05").parse().unwrap(), param(1, "10").parse().unwrap()),
        "beam" => run_beam_search(input, out_dir, param(0, "25").parse().unwrap()),
        "ls" => run_local_search(input, out_dir, &param(0, "leaf")),
        "vnd" => run_vnd(input, out_dir),
        "grasp" => run_grasp(input, out_dir, param(0, "0.05").parse().unwrap(), param(1, "10").parse().unwrap()),
        "sa" => run_simulated_annealing(input, out_dir, param(0, "0.95").parse().unwrap(), param(1, "5").parse().unwrap()),
        _ => panic!("unknown method {method}"),
    }
}
