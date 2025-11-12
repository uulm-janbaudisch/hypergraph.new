#[cfg(feature = "cxx")]
mod cxx;

mod snapshot;

use crate::snapshot::Snapshot;
use hypergraph::{Hypergraph, Net, Weight};
use nohash::IntSet;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::iter::Sum;
use std::ops::{AddAssign, SubAssign};

type Vertex = usize;
type Gain = isize;

pub trait PartitionWeight: Weight + PartialOrd + Sum + AddAssign + SubAssign + Into<f64> {
    fn to_f64(self) -> f64 {
        self.into()
    }
}

impl<W: Weight + PartialOrd + Sum + AddAssign + SubAssign + Into<f64>> PartitionWeight for W {}

pub fn partition_fm<W: PartitionWeight>(hypergraph: &Hypergraph<W>) -> Vec<usize> {
    let partition = Partition::new(hypergraph);
    let mut fm = FM::new(partition);
    fm.run()
}

/// A partition consisting of two blocks.
#[derive(Debug)]
struct Partition<'a, W: PartitionWeight> {
    /// Indicates which block each vertex is in.
    block_map: Vec<bool>,
    /// The total weight of each block.
    block_weights: Vec<W>,
    /// The hypergraph to get the vertex weight from.
    hypergraph: &'a Hypergraph<W>,
    /// `smax`, the largest weight of all vertices.
    weight_max: f64,
    /// `rW`, the scaled total weight of all vertices.
    weight_total_ratio: f64,
}

impl<'a, W: PartitionWeight> Partition<'a, W> {
    pub fn new(hypergraph: &'a Hypergraph<W>) -> Self {
        // TODO: ensure balance

        let vertices = hypergraph.order();

        let mut block_map = vec![false; vertices];
        let mut block_weights = vec![W::default(); 2];

        let mut dfs = hypergraph.dfs();

        // TODO: target the actual (half) weight
        while block_weights[1].to_f64() <= vertices as f64 / 2.0 {
            let vertex = dfs.next().unwrap();
            block_map[vertex] = true;
            block_weights[1] += hypergraph.vertices[vertex].weight;
        }

        block_map
            .iter()
            .enumerate()
            .filter(|(_vertex, block)| !*block)
            .for_each(|(vertex, _block)| block_weights[0] += hypergraph.vertices[vertex].weight);

        let weight_max = hypergraph
            .vertices
            .iter()
            .map(|vertex| vertex.weight)
            // TODO: what to do about PartialOrd types?
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal))
            .unwrap_or_default()
            .to_f64();

        let weight_total_ratio = 0.5 * block_weights.iter().copied().sum::<W>().to_f64();

        Self {
            block_map,
            block_weights,
            hypergraph,
            weight_max,
            weight_total_ratio,
        }
    }

    pub fn block_containing(&self, vertex: Vertex) -> usize {
        self.block_map[vertex].into()
    }

    pub fn move_vertex(&mut self, vertex: Vertex) {
        // Swap the block marker.
        let from = self.block_map[vertex];
        let to = !from;
        self.block_map[vertex] = to;

        // Adapt the weights of both blocks accordingly.
        let weight = self.hypergraph.vertices[vertex].weight;
        self.block_weights[usize::from(from)] -= weight;
        self.block_weights[usize::from(to)] += weight;
    }

    /// Calculates whether moving the given vertex would still leave the partition balanced.
    pub fn would_be_balanced(&self, vertex: Vertex) -> bool {
        let vertex_weight = self.hypergraph.vertices[vertex].weight.to_f64();

        // Calculate the adapted weights of the block the vertex is removed from.
        let from: usize = self.block_map[vertex].into();
        let weight_from = self.block_weights[from].to_f64() - vertex_weight;

        self.weight_total_ratio - self.weight_max <= weight_from
            && weight_from <= self.weight_total_ratio + self.weight_max
    }

    /// Checks whether a net is cut by the partition.
    fn is_cut(&self, net: &Net) -> bool {
        if net.is_empty() {
            return false;
        }

        let block_of_first = self.block_map[net[0]];

        net.iter()
            .any(|&vertex| self.block_map[vertex] != block_of_first)
    }

    /// Calculates the weight of the cutset (the set of nets spanning both blocks).
    pub fn cut_weight(&self) -> usize {
        self.hypergraph
            .nets
            .iter()
            .filter(|net| self.is_cut(net))
            .count()
    }

    /// Creates a snapshot of the current partition.
    fn snapshot(&self) -> Snapshot {
        Snapshot::new(self.block_map.clone(), self.cut_weight())
    }

    /// Restores the partition from the given snapshot.
    fn restore(&mut self, snapshot: &Snapshot) {
        self.block_map = snapshot.partition.clone();
        self.block_weights = vec![W::default(); 2];

        self.block_map
            .iter()
            .map(|&block| usize::from(block))
            .enumerate()
            .for_each(|(vertex, block)| {
                self.block_weights[block] += self.hypergraph.vertices[vertex].weight;
            });
    }
}

/// Structure to control the [Fiduccia-Mattheyses](https://doi.org/10.1109/DAC.1982.1585498)
/// algorithm for hypergraph partitioning.
///
/// The original description uses the term `cell` for vertices, this implementation uses `vertex`.
#[derive(Debug)]
struct FM<'a, W: PartitionWeight> {
    /// The partition the algorithm is operating on.
    partition: Partition<'a, W>,
    /// Map from a gain value to vertices with the specific current.
    gain_map: BTreeMap<Gain, IntSet<Vertex>>,
    /// The gain of a vertex.
    gains: Vec<Gain>,
    /// Vertices still allowed to move in the current pass.
    is_free: Vec<bool>,
    /// The number of vertices a net has in each block.
    block_net_counts: Vec<Vec<usize>>,
    /// The best partition seen yet.
    current_best: Option<Snapshot>,
}

impl<'a, W: PartitionWeight> FM<'a, W> {
    /// Creates a new structure to run the Fiduccia-Mattheyses algorithm.
    pub fn new(partition: Partition<'a, W>) -> Self {
        let vertices = partition.hypergraph.order();

        Self {
            partition,
            gain_map: BTreeMap::new(),
            gains: vec![0; vertices],
            is_free: vec![true; vertices],
            block_net_counts: vec![Vec::new(); 2],
            current_best: None,
        }
    }

    /// Performs the Fiduccia-Mattheyses algorithm.
    ///
    /// Returns the final partition.
    pub fn run(&mut self) -> Vec<usize> {
        loop {
            self.initialize();
            let current = self.pass();

            if self.current_best.is_none() {
                dbg!(&current.score);
                self.current_best = Some(current);
                continue;
            }

            let best = self.current_best.as_ref().unwrap();

            if &current < best {
                dbg!(&current.score);
                self.current_best = Some(current);
                continue;
            }

            break;
        }

        self.current_best
            .as_ref()
            .unwrap()
            .partition
            .iter()
            .map(|&block| block.into())
            .collect()
    }

    /// Runs a single pass of Fiduccia-Mattheyses.
    ///
    /// Returns the best partition found during the pass.
    fn pass(&mut self) -> Snapshot {
        let mut best = self.partition.snapshot();

        loop {
            if !self.move_best() {
                break;
            }

            let current = self.partition.snapshot();

            if current < best {
                best = current;
            }
        }

        best
    }

    /// Find the vertex with the highest gain which keeps the partition balanced when moved.
    fn best_vertex(&self) -> Option<Vertex> {
        // Consider the gain values for the current block.
        self.gain_map
            .values()
            // Start from the highest gain.
            // `BTreeMap` ensures that the last key is the highest and the first the lowest value.
            .rev()
            // Take all vertices with a given gain value.
            .flat_map(|vertices| vertices.iter())
            .copied()
            // Find the first vertex that is free and would keep balance when moved.
            .find(|&vertex| self.is_free[vertex] && self.partition.would_be_balanced(vertex))
    }

    /// Moves the given vertex to its complimentary block.
    fn move_vertex(&mut self, vertex: Vertex) {
        let from = self.partition.block_map[vertex];

        let from_block: usize = from.into();
        let to_block: usize = (!from).into();

        // Move the vertex in the partition.
        self.partition.move_vertex(vertex);

        // Lock it.
        self.is_free[vertex] = false;

        // Adjust gains of neighbors.
        self.partition.hypergraph.vertices[vertex]
            .nets
            .iter()
            .for_each(|&net| {
                let to_net = self.block_net_counts[to_block][net];

                if to_net == 0 {
                    self.update_net_gains(net, 1);
                }

                if to_net == 1 {
                    let vertex = self.vertex_of_net_in_block(net, to_block);
                    self.update_gain(vertex, -1);
                }

                self.block_net_counts[from_block][net] -= 1;
                self.block_net_counts[to_block][net] += 1;

                let from_net = self.block_net_counts[from_block][net];

                if from_net == 0 {
                    self.update_net_gains(net, -1);
                }

                if from_net == 1 {
                    let vertex = self.vertex_of_net_in_block(net, from_block);
                    self.update_gain(vertex, 1);
                }
            });
    }

    /// Finds the best vertex to move and moves it.
    ///
    /// Returns `true` when a move occurred and `false` if not.
    fn move_best(&mut self) -> bool {
        // Find the best vertex.
        if let Some(vertex) = self.best_vertex() {
            self.move_vertex(vertex);
            return true;
        }

        false
    }

    /// Initializes the partition, free list, block net counts and gains.
    fn initialize(&mut self) {
        // Restore best partition found so far.
        if let Some(best) = &self.current_best {
            self.partition.restore(best);
        }

        self.is_free = vec![true; self.partition.hypergraph.order()];
        self.calculate_block_net_counts();
        self.initialize_gains();
    }

    /// Calculates the number of vertices a net has in each block.
    fn calculate_block_net_counts(&mut self) {
        // Reset the currently saved values.
        self.block_net_counts.iter_mut().for_each(|net_counts| {
            net_counts.clear();
            net_counts.resize(self.partition.hypergraph.size(), 0);
        });

        // For each net, update the vertex count per block.
        self.partition
            .hypergraph
            .nets
            .iter()
            .enumerate()
            .for_each(|(net_i, net)| {
                net.iter()
                    .map(|&vertex| self.partition.block_containing(vertex))
                    .for_each(|block| self.block_net_counts[block][net_i] += 1);
            });
    }

    /// Initializes all vertex gains for the current partition.
    fn initialize_gains(&mut self) {
        // Clear all existing gain entries.
        self.gain_map.clear();

        self.is_free
            .iter()
            .filter(|free| **free)
            .enumerate()
            .for_each(|(vertex, _free)| {
                self.gains[vertex] = 0;

                let from = self.partition.block_map[vertex];
                let block_from: usize = from.into();
                let block_to: usize = (!from).into();

                self.partition.hypergraph.vertices[vertex]
                    .nets
                    .iter()
                    .for_each(|&net| {
                        if self.block_net_counts[block_from][net] == 1 {
                            self.gains[vertex] += 1;
                        }

                        if self.block_net_counts[block_to][net] == 0 {
                            self.gains[vertex] -= 1;
                        }
                    });

                // Enter the vertex into the corresponding gain level for its block.
                self.gain_map
                    .entry(self.gains[vertex])
                    .or_default()
                    .insert(vertex);
            });

        self.is_free
            .iter()
            .filter(|free| **free)
            .enumerate()
            .for_each(|(vertex, _free)| {
                // Enter the vertex into the corresponding gain level for its block.
                self.gain_map
                    .entry(self.gains[vertex])
                    .or_default()
                    .insert(vertex);
            });
    }

    /// Updates the gain of a vertex by the specified amount.
    fn update_gain(&mut self, vertex: Vertex, add_gain: Gain) {
        // Only update free vertices.
        if !self.is_free[vertex] {
            return;
        }

        // Get the current gain and calculate the new one.
        let current = self.gains[vertex];
        let new = current + add_gain;

        // Remove the vertex from the old gain entry.
        self.gain_map.get_mut(&current).unwrap().remove(&vertex);

        // Set the new gain and add the vertex to the corresponding gain entry.
        self.gains[vertex] = new;
        self.gain_map.entry(new).or_default().insert(vertex);
    }

    /// Updates the gain of all vertices in the specified net.
    fn update_net_gains(&mut self, net: usize, add_gain: Gain) {
        self.partition.hypergraph[net]
            .iter()
            .for_each(|&vertex| self.update_gain(vertex, add_gain));
    }

    /// Returns the first vertex in the specified net and block.
    fn vertex_of_net_in_block(&self, net: usize, block: usize) -> Vertex {
        *self.partition.hypergraph[net]
            .iter()
            .find(|&&vertex| self.partition.block_containing(vertex) == block)
            .expect("Failed to find vertex of net in block")
    }
}
