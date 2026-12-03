use std::io;
use std::path::Path;

#[derive(Clone, Copy)]
pub struct Edge {
    pub u: usize,
    pub v: usize,
    pub w: u64,
}

impl Edge {
    /// The endpoint of the edge that is not `x`.
    pub fn other(&self, x: usize) -> usize { if self.u == x { self.v } else { self.u } }
}

pub struct Instance {
    pub name: String, // file name without path or extension
    pub n: usize,     // number of vertices
    pub p: usize,     // number of edges
    pub k: usize,     // number of nodes to be spanned
    pub m: usize,     // number of ressources

    pub edges: Vec<Edge>,
    node_res: Vec<u64>,            // node_res[v * m + l]
    edge_res: Vec<u64>,            // edge_res[e * m + l]
    adj: Vec<Vec<(usize, usize)>>, // adj[v] = [(neighbour, edge_id), ...]
}

impl Instance {
    pub fn parse(file_path: &Path) -> io::Result<Self> {
        let content = std::fs::read_to_string(file_path)?;
        let mut tokens = content.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace);

        let mut next = || -> io::Result<u64> {
            tokens
                .next()
                .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "missing token"))?
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        };

        // Parameters
        let n = next()? as usize;
        let p = next()? as usize;
        let k = next()? as usize;
        let m = next()? as usize;

        // node parsing
        let mut node_res: Vec<u64> = vec![0; n * m];
        for i in 0..n * m {
            node_res[i] = next()? as u64;
        }

        // edge parsing
        let mut edges: Vec<Edge> = vec![Edge { u: 0, v: 0, w: 0 }; p];
        let mut edge_res: Vec<u64> = vec![0; p * m];
        let mut adj: Vec<Vec<(usize, usize)>> = vec![vec![]; n as usize];

        for i in 0..p {
            let ui = next()? as usize - 1;
            let vi = next()? as usize - 1;
            let wi = next()? as u64;
            edges[i] = Edge { u: ui, v: vi, w: wi };
            adj[ui].push((vi, i));
            adj[vi].push((ui, i));

            for j in 0..m {
                let rij = next()? as u64;
                edge_res[i * m + j] = rij;
            }
        }

        let name = file_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();

        Ok(Self { name, n, p, k, m, edges, node_res, edge_res, adj })
    }

    // nodes
    pub fn node_res(&self, v: usize) -> &[u64] { &self.node_res[v * self.m..(v + 1) * self.m] }
    pub fn neighbours(&self, v: usize) -> &[(usize, usize)] { &self.adj[v] }
    pub fn degree(&self, v: usize) -> usize { self.adj[v].len() }

    // edges
    pub fn edge(&self, e: usize) -> &Edge { &self.edges[e] }
    pub fn weight(&self, e: usize) -> u64 { self.edges[e].w }
    pub fn edge_res(&self, e: usize) -> &[u64] { &self.edge_res[e * self.m..(e + 1) * self.m] }
    pub fn iter_edges(&self) -> impl Iterator<Item = (usize, &Edge)> { self.edges.iter().enumerate() }

    /// Normalisation constants: (mean edge weight, mean edge use of each resource, at least 1).
    pub fn means(&self) -> (f64, Vec<f64>) {
        let w_mean = self.edges.iter().map(|e| e.w as f64).sum::<f64>() / self.p as f64;
        let res_mean = (0..self.m)
            .map(|l| ((0..self.p).map(|e| self.edge_res(e)[l] as f64).sum::<f64>() / self.p as f64).max(1.0))
            .collect();
        (w_mean, res_mean)
    }
}
