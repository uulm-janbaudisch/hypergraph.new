use crate::{Hypergraph, Net, Weight};
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;

/// A partition of a hypergraph.
///
/// Assigns each vertex to a block.
pub struct Partition(Vec<usize>);

impl Partition {
    /// Checks whether a net is cut by the partition.
    fn is_cut(&self, net: &Net) -> bool {
        if net.is_empty() {
            return false;
        }

        let block_of_first = self.0[net[0]];

        net.iter().any(|&vertex| self.0[vertex] != block_of_first)
    }

    /// Calculates the weight of the cutset (the set of nets spanning multiple blocks).
    pub fn cut_weight<W: Weight>(&self, hypergraph: &Hypergraph<W>) -> usize {
        hypergraph
            .nets
            .iter()
            .filter(|net| self.is_cut(net))
            .count()
    }
}

impl Display for Partition {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|block| writeln!(f, "{}", block))
    }
}

impl FromStr for Partition {
    type Err = ParseIntError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let partition = input
            .lines()
            .map(usize::from_str)
            .collect::<Result<Vec<usize>, Self::Err>>()?;

        Ok(Partition(partition))
    }
}
