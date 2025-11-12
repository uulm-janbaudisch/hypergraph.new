use std::cmp::Ordering;

#[derive(Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub partition: Vec<bool>,
    pub score: usize,
}

impl Snapshot {
    pub fn new(partition: Vec<bool>, score: usize) -> Self {
        Self { partition, score }
    }
}

impl Ord for Snapshot {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score.cmp(&other.score)
    }
}

impl PartialOrd for Snapshot {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
