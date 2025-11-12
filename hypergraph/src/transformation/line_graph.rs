use crate::{Hypergraph, Weight};
use petgraph::Undirected;
use petgraph::csr::Csr;
use petgraph::graph::{DefaultIx, Graph};
use std::collections::HashSet;

impl<W: Weight> Hypergraph<W> {
    /// Generates the edges for a line graph.
    fn line_graph_edges(&self) -> Vec<(DefaultIx, DefaultIx)> {
        // Convert the nets into sets for calculating intersections.
        let nets: Vec<HashSet<usize>> = self
            .nets
            .iter()
            .map(|net| net.iter().copied().collect())
            .collect();

        let mut edges = Vec::new();

        // Consider each combination of nets.
        nets.iter()
            .enumerate()
            .flat_map(|(i_a, a)| {
                nets.clone()
                    .into_iter()
                    .enumerate()
                    // Ensure that each combination is only considered once.
                    .skip(i_a)
                    .map(move |(i_b, b)| ((i_a as DefaultIx, a), (i_b as DefaultIx, b)))
            })
            // Create an edge for each nonempty intersection.
            .for_each(|((i_a, a), (i_b, b))| {
                if a.intersection(&b).next().is_some() {
                    edges.push((i_a, i_b));
                }
            });

        edges
    }

    /// Generates a [line graph](https://en.wikipedia.org/wiki/Line_graph_of_a_hypergraph), where
    /// each nonempty intersection of two nets is represented by an edge.
    pub fn line_graph(&self) -> Graph<(), (), Undirected> {
        Graph::from_edges(self.line_graph_edges())
    }

    /// Generates a [line graph](https://en.wikipedia.org/wiki/Line_graph_of_a_hypergraph) as CSR.
    pub fn line_graph_csr(&self) -> Csr<(), (), Undirected> {
        Csr::from_sorted_edges(&self.line_graph_edges()).expect("Failed to build CSR")
    }
}
