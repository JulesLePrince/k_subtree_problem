# RC-k-ST heuristics

Construction heuristics, local search and metaheuristics for the Resource-Constrained k-Subtree Problem (Heuristic Optimization, assignment 1).

## Running it

```
cargo run --release -- <method> <instance file> <output folder> [parameters...]
```

The solution is written to `<output folder>/<instance name>.txt` (the folder is created if needed), and the weight and feasibility are printed.

| method    | what it does                              | parameters (default)              |
|-----------|-------------------------------------------|-----------------------------------|
| `greedy`  | deterministic greedy                      | `n_roots` (10)                    |
| `rgreedy` | randomized greedy, keeps the best run     | `alpha` (0.05), `runs` (10)       |
| `beam`    | beam search                               | `beta` (25)                       |
| `ls`      | greedy + local search, best improvement   | `node`, `leaf` or `edge` (leaf)   |
| `vnd`     | greedy + VND over the 3 neighbourhoods    | none                              |
| `grasp`   | randomized greedy + VND, repeated         | `alpha` (0.05), `iterations` (10) |
| `sa`      | greedy + simulated annealing              | `cooling` (0.95), `iters_per_node` (5) |

For example:

```
cargo run --release -- sa ../instances/test/100/n100_k30_m2_s20004.txt solutions/sa 0.9
```

Parameters are positional, so to change the second one you have to give the first one too.

## How the code is organised

- `instance.rs`: reads an instance file (graph, node yields, edge weights and consumptions).
- `solution.rs`: a tree being built or improved. It keeps its weight and per-resource slack up to date, so moves are evaluated by delta (`eval_after`) without copying anything.
- `construction/`: builds a solution from scratch, behind the `Construction` trait: `greedy.rs` (deterministic and randomized) and `beamsearch.rs`.
- `localsearch/`: the `Neighborhood` trait and the moves (`mod.rs`), the three neighbourhoods (node swap, leaf swap, edge exchange in `neighborhoods.rs`), plus `local_search.rs` and `vnd.rs`.
- `metaheuristic/`: methods built on top of the two folders above: `grasp.rs` (randomized greedy + VND, repeated) and `simulated_annealing.rs`.
- `main.rs`: one small `run_*` function per method, and the command-line parsing.

A solution is compared on `(violation, weight)`: a feasible tree always beats an infeasible one, then lighter is better.

`examples/` holds the scripts we used for the experiments and parameter tuning (`solve.rs`, `sa_cooling.rs`, ...), and `tests/` has a few sanity checks (`cargo test`).
