#[derive(Clone)]
pub struct SparseSet {
    items: Vec<usize>,
    pos: Vec<usize>, // pos[x] = index of x in items, usize::MAX if absent
}

impl SparseSet {
    pub fn new(capacity: usize) -> Self {
        Self { items: Vec::new(), pos: vec![usize::MAX; capacity] }
    }

    pub fn contains(&self, x: usize) -> bool { self.pos[x] != usize::MAX }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn as_slice(&self) -> &[usize] { &self.items }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }

    pub fn insert(&mut self, x: usize) {
        if !self.contains(x) {
            self.pos[x] = self.items.len();
            self.items.push(x);
        }
    }

    pub fn remove(&mut self, x: usize) {
        if self.contains(x) {
            let i = self.pos[x];
            self.items.swap_remove(i);
            if i < self.items.len() {
                self.pos[self.items[i]] = i;
            }
            self.pos[x] = usize::MAX;
        }
    }
}
