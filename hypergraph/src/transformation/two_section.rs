use crate::{Hypergraph, Weight};
use petgraph::Undirected;
use petgraph::csr::{Csr, DefaultIx};

impl<W: Weight> Hypergraph<W> {
    /// Generates the edges for a 2-section.
    ///
    /// Each edge is weighted by the number of its occurrences.
    fn two_section_edges(&self) -> Vec<(DefaultIx, DefaultIx, u32)> {
        // Create an edge for each pair of adjacent vertices.
        let mut edges: Vec<(DefaultIx, DefaultIx)> = self
            .nets
            .iter()
            // For each net ...
            .flat_map(|net| {
                // ... consider each vertex in the net.
                net.iter().enumerate().flat_map(|(i_a, &a)| {
                    // Combine each vertex with all other vertices.
                    net.iter()
                        // Only consider each combination once.
                        .skip(i_a + 1)
                        .flat_map(move |&b| {
                            // Create edges in both directions.
                            [
                                (a as DefaultIx, b as DefaultIx),
                                (b as DefaultIx, a as DefaultIx),
                            ]
                            .into_iter()
                        })
                })
            })
            .collect();

        // Sort the edges so that edges combining the same vertices are next to each other.
        edges.sort_unstable();

        // Edges connecting the same two vertices are combined into a single edge with the weight
        // being the number of occurrences.

        // Start with the first edge.
        let (first_a, first_b) = edges.first().unwrap();
        let initial = (*first_a, *first_b, 0);

        // For each edge ...
        edges.into_iter().fold(vec![initial], |mut acc, (a, b)| {
            // ... check the previously handled edge.
            let (previous_a, previous_b, weight) = acc.last_mut().unwrap();

            // If they connect the same vertices, increase the weight.
            if (*previous_a, *previous_b) == (a, b) {
                *weight += 1;
            } else {
                // Otherwise, it is a new edge.
                acc.push((a, b, 1));
            }

            acc
        })
    }

    /// Generates a 2-section, where vertices are connected if they are adjacent in the hypergraph.
    ///
    /// The weight of each edge represents the number of connections between the vertices in the
    /// hypergraph.
    pub fn two_section_csr(&self) -> Csr<(), u32, Undirected> {
        Csr::from_sorted_edges(&self.two_section_edges()).expect("Failed to build CSR")
    }
}
