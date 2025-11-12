use crate::Header;
use std::collections::HashSet;
use std::fmt::Display;
use std::iter;

pub type Weight = u32;
pub type VertexIndex = usize;
pub type NetIndex = usize;
pub type Pin = (VertexIndex, NetIndex);

/// A collection of vertices.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Net(pub Vec<VertexIndex>);

impl Net {
    /// Returns an iterator over the vertices of this net.
    pub fn iter(&self) -> impl Iterator<Item = &VertexIndex> {
        self.0.iter()
    }

    /// Checks whether this net contains no vertices.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl FromIterator<VertexIndex> for Net {
    fn from_iter<T: IntoIterator<Item = VertexIndex>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Display for Net {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let last = self.0.len() - 1;
        self.0.iter().enumerate().try_for_each(|(i, vertex)| {
            write!(f, "{}", vertex)?;

            // All but the last vertex should have a space appended as a separator.
            if i != last {
                write!(f, " ")?;
            }

            Ok(())
        })
    }
}

/// A hypergraph structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hypergraph {
    /// Information on the type of hypergraph.
    pub header: Header,
    /// The nets of the hypergraph.
    pub nets: Vec<Net>,
    /// The weight for vertices.
    pub vertex_weights: Vec<Weight>,
    /// The weight for nets.
    pub net_weights: Vec<Weight>,
}

// TODO: add normalize method for one-indexed graphs

impl Hypergraph {
    /// Removes empty nets and their weights.
    pub fn trim(&mut self) {
        let empty_nets: HashSet<usize> = self
            .nets
            .iter()
            .enumerate()
            .filter_map(|(index, net)| if net.is_empty() { Some(index) } else { None })
            .collect();

        // TODO: `trim`?
        self.nets = self
            .nets
            .iter()
            .enumerate()
            .filter_map(|(index, net)| {
                if empty_nets.contains(&index) {
                    None
                } else {
                    Some(net)
                }
            })
            .cloned()
            .collect();

        if !self.header.format.contains_net_weights() {
            return;
        }

        self.net_weights = self
            .net_weights
            .iter()
            .enumerate()
            .filter_map(|(index, weight)| {
                if empty_nets.contains(&index) {
                    None
                } else {
                    Some(weight)
                }
            })
            .copied()
            .collect();
    }

    /// Creates the corresponding dual hypergraph.
    ///
    /// Vertices become nets containing their pins.
    pub fn dual(&self) -> Self {
        let mut nets = vec![Net::default(); self.header.num_vertices];

        // Consider each pin.
        self.pins().for_each(|(vertex, net)| {
            // `1`-indexed graphs need their vertex and net indices adapted accordingly.
            let (vertex, net) = if self.header.one_indexed {
                (vertex - 1, net + 1)
            } else {
                (vertex, net)
            };

            // Add the net this pin is referencing as a vertex to the net representing the original vertex.
            nets.get_mut(vertex).unwrap().0.push(net);
        });

        Self {
            header: Header {
                num_nets: self.header.num_vertices,
                num_vertices: self.header.num_nets,
                format: self.header.format.dual(),
                one_indexed: self.header.one_indexed,
            },
            nets,
            vertex_weights: self.net_weights.clone(),
            net_weights: self.vertex_weights.clone(),
        }
    }

    /// Iterates over all pins (vertex - net pair) of the hypergraph.
    pub fn pins(&self) -> impl Iterator<Item = Pin> + '_ {
        // Consider each net ...
        self.nets
            .iter()
            .enumerate()
            // ... creating an iterator per net for all vertices in it with the corresponding index.
            .flat_map(|(net_index, net)| {
                iter::repeat(net_index)
                    .zip(net.iter())
                    .map(|(net_index, &vertex)| (vertex, net_index))
            })
    }

    /// Calculates the number of pins in this hypergraph.
    pub fn pin_count(&self) -> usize {
        self.nets.iter().flat_map(Net::iter).count()
    }

    /// Iterates over each vertex in the hypergraph exactly once.
    pub fn vertices(&self) -> impl Iterator<Item = &VertexIndex> {
        // Set tracking which vertices were already seen.
        let mut vertices = HashSet::new();

        // Iterate over each net ...
        self.nets
            .iter()
            // ... and each vertex within ...
            .flat_map(Net::iter)
            // ... only taking those that were not seen before.
            .filter(move |&&vertex| vertices.insert(vertex))
    }
}

impl From<Net> for hypergraph::Net {
    fn from(net: Net) -> Self {
        net.0
    }
}

impl<W> From<Hypergraph> for hypergraph::Hypergraph<W>
where
    W: hypergraph::Weight + From<u32>,
{
    // TODO: support net weights
    /// Creates a hypergraph from the parsed format.
    ///
    /// Currently, net weights are not supported.
    fn from(hypergraph: Hypergraph) -> Self {
        let vertices = hypergraph
            .vertices()
            .map(|vertex| {
                let vertex = if hypergraph.header.one_indexed {
                    vertex - 1
                } else {
                    *vertex
                };

                if hypergraph.header.format.contains_vertex_weights() {
                    hypergraph::Vertex::new(hypergraph.vertex_weights[vertex].into())
                } else {
                    hypergraph::Vertex::new(1.into())
                }
            })
            .collect();

        let mut nets: Vec<hypergraph::Net> =
            hypergraph.nets.clone().into_iter().map(Net::into).collect();

        if hypergraph.header.one_indexed {
            nets.iter_mut()
                .flat_map(|net| net.iter_mut())
                .for_each(|vertex| *vertex -= 1);
        }

        let mut out = Self { vertices, nets };

        hypergraph.pins().for_each(|(vertex, net)| {
            let vertex = if hypergraph.header.one_indexed {
                vertex - 1
            } else {
                vertex
            };

            out.vertices[vertex].nets.push(net);
        });

        out
    }
}

#[cfg(test)]
mod test {
    use super::Hypergraph;
    use crate::{Format, Header, Net};

    fn graph() -> Hypergraph {
        Hypergraph {
            header: Header {
                num_nets: 3,
                num_vertices: 4,
                format: Format::Unweighted,
                one_indexed: false,
            },
            nets: vec![Net(vec![0, 1]), Net(vec![1, 2, 3]), Net(vec![0, 3])],
            vertex_weights: vec![],
            net_weights: vec![],
        }
    }

    #[test]
    fn dual_unweighted() {
        let primal = graph();

        let dual = Hypergraph {
            header: Header {
                num_nets: 4,
                num_vertices: 3,
                format: Format::Unweighted,
                one_indexed: false,
            },
            nets: vec![
                Net(vec![0, 2]),
                Net(vec![0, 1]),
                Net(vec![1]),
                Net(vec![1, 2]),
            ],
            vertex_weights: vec![],
            net_weights: vec![],
        };

        assert_eq!(primal.dual(), dual);
        assert_eq!(primal.dual().dual(), primal);
    }
}
