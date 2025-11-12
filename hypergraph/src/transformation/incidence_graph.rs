use crate::{Hypergraph, Weight};
use petgraph::Undirected;
use petgraph::csr::{Csr, DefaultIx};

impl<W: Weight> Hypergraph<W> {
    /// Generates the edges for an incidence graph.
    fn incidence_edges(&self) -> Vec<(DefaultIx, DefaultIx)> {
        // Add indices for vertices representing nets after the original vertices.
        let net_start = self.order();

        // An edge is created for each pin (vertex - net pair).
        let mut edges: Vec<(DefaultIx, DefaultIx)> = self
            .vertices
            .iter()
            .enumerate()
            .flat_map(|(i, vertex)| {
                vertex.nets.iter().flat_map(move |&net| {
                    let net = net + net_start;

                    // Add edges in both directions.
                    [(i as u32, net as u32), (net as u32, i as u32)].into_iter()
                })
            })
            .collect();

        edges.sort_unstable();
        edges.dedup();

        edges
    }

    /// Generates an [incidence graph](https://en.wikipedia.org/wiki/Hypergraph#Incidence_graph) as
    /// CSR, where each pin (vertex - net pair) is represented by an edge.
    pub fn incidence_graph_csr(&self) -> Csr<(), (), Undirected> {
        Csr::from_sorted_edges(&self.incidence_edges()).expect("Failed to build CSR")
    }
}
