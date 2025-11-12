use crate::search::SearchIterator;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::iter::Sum;
use std::ops::Index;

pub type Net = Vec<usize>;

pub trait Weight: Sized + Copy + Default + Debug + Sum {}

impl<W: Sized + Copy + Default + Debug + Sum> Weight for W {}

/// A vertex of a hypergraph.
#[derive(Clone, Debug, Default)]
pub struct Vertex<W: Weight> {
    /// The nets this vertex is incident to.
    pub nets: Vec<usize>,
    /// The weight of this net.
    pub weight: W,
}

impl<W: Weight> Vertex<W> {
    /// Creates a new vertex without any pins.
    pub fn new(weight: W) -> Vertex<W> {
        Self {
            nets: Vec::new(),
            weight,
        }
    }
}

/// A hypergraph.
#[derive(Clone, Debug)]
pub struct Hypergraph<W: Weight> {
    /// The vertices of this hypergraph.
    pub vertices: Vec<Vertex<W>>,
    /// The nets of this hypergraph.
    pub nets: Vec<Net>,
}

impl<W: Weight> Hypergraph<W> {
    /// Creates an empty hypergraph.
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            nets: Vec::new(),
        }
    }

    /// Creates a new hypergraph from the given nets.
    ///
    /// Vertices are weighted using the given weight.
    pub fn from_nets(nets: Vec<Net>, weight: W) -> Self {
        let vertex_count = nets
            .iter()
            .flat_map(|net| net.iter())
            .max()
            .copied()
            .unwrap_or_default()
            + 1;

        let mut vertices = vec![Vertex::new(weight); vertex_count];

        nets.iter().enumerate().for_each(|(i, net)| {
            net.iter().for_each(|&vertex| {
                vertices[vertex].nets.push(i);
            });
        });

        Self { vertices, nets }
    }

    /// Adds a pin (net - vertex pair) to the hypergraph.
    pub fn add_pin(&mut self, net: usize, vertex: usize) {
        // TODO: what to do if the net does not exist?
        // TODO: what to do if vertex does not exist?

        // Add or update the vertex.
        self.vertices
            .get_mut(vertex)
            .expect("Vertex not found.")
            .nets
            .push(net);

        // TODO: change?
        // Ensure the net is present.
        if self.nets.len() <= net {
            self.nets.resize(net + 1, Vec::new());
        }

        // Add the vertex to the net.
        self.nets[net].push(vertex);
    }

    /// Adds a net with vertices to the hypergraph.
    pub fn add_net<'a>(&mut self, net: Net) {
        // TODO: what to do if vertex does not exist?

        // The index for the added net is the current size of the hypergraph.
        let net_i = self.size();

        // TODO: change?
        // Ensure that each vertex exists, adding it if necessary.
        net.iter().for_each(|&vertex| {
            self.vertices
                .get_mut(vertex)
                .expect("Vertex not found.")
                .nets
                .push(net_i);
        });

        self.nets.push(net);
    }

    /// The number of nets in the hypergraph.
    pub fn size(&self) -> usize {
        self.nets.len()
    }

    /// The number of vertices in the hypergraph.
    pub fn order(&self) -> usize {
        self.vertices.len()
    }

    /// The sum of all vertex weights.
    pub fn weight(&self) -> W {
        self.vertices.iter().map(|vertex| vertex.weight).sum()
    }

    /// Determines whether the hypergraph contains no vertices.
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    /// Creates an iterator over all vertices adjacent to the specified one.
    pub fn neighbors(&self, vertex: usize) -> impl Iterator<Item = &usize> {
        self.vertices
            .get(vertex)
            .expect("Vertex not found.")
            .nets
            .iter()
            .flat_map(|&net| self.nets[net].iter())
    }

    /// Removes duplicate nets.
    pub fn simplify(&mut self) {
        self.nets.iter_mut().for_each(|net| {
            net.sort_unstable();
            net.dedup();
        });

        self.nets.sort_unstable();
        self.nets.dedup();
    }

    /// Creates the corresponding dual hypergraph.
    ///
    /// Vertices become nets containing their pins. Nets become vertices using the default weight.
    pub fn dual(&self) -> Self {
        let nets = self
            .vertices
            .iter()
            .map(|vertex| vertex.nets.clone())
            .collect();

        Self::from_nets(nets, W::default())
    }

    /// Iterates over the vertices via [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search).
    pub fn bfs(&'_ self) -> SearchIterator<'_, W, VecDeque<usize>> {
        SearchIterator::new(self)
    }

    /// Iterates over the vertices via [depth-first search](https://en.wikipedia.org/wiki/Depth-first_search).
    pub fn dfs(&'_ self) -> SearchIterator<'_, W, Vec<usize>> {
        SearchIterator::new(self)
    }
}

impl<W: Weight> Default for Hypergraph<W> {
    fn default() -> Self {
        Self::new()
    }
}

impl<W: Weight> Index<usize> for Hypergraph<W> {
    type Output = Net;

    fn index(&self, index: usize) -> &Self::Output {
        self.nets[index].as_ref()
    }
}
