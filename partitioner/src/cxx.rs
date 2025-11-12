use super::partition_fm;
use cxx::CxxVector;

struct Hypergraph(hypergraph::Hypergraph<u32>);

impl Hypergraph {
    fn new() -> Self {
        Self(hypergraph::Hypergraph::new())
    }
}

fn new_hypergraph() -> Box<Hypergraph> {
    Box::new(Hypergraph::new())
}

fn add_net(hypergraph: &mut Hypergraph, net: &CxxVector<usize>) {
    let net = net.iter().copied().collect::<Vec<usize>>();
    hypergraph.0.add_net(net);
}

fn partition(hypergraph: &Hypergraph) -> Vec<usize> {
    partition_fm(&hypergraph.0)
}

#[cxx::bridge]
mod ffi {
    extern "Rust" {
        type Hypergraph;

        fn new_hypergraph() -> Box<Hypergraph>;
        fn add_net(hypergraph: &mut Hypergraph, net: &CxxVector<usize>);
        fn partition(hypergraph: &Hypergraph) -> Vec<usize>;
    }
}
