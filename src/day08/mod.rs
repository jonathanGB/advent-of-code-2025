use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{solver::Solver, utils::generate_benchmark};

#[derive(Debug)]
struct Position3D {
    x: u64,
    y: u64,
    z: u64,
}

impl From<&str> for Position3D {
    // 3D coordinates are represented like "x,y,z".
    fn from(value: &str) -> Self {
        let (x, y_and_z) = value.split_once(',').unwrap();
        let (y, z) = y_and_z.split_once(',').unwrap();

        let (x, y, z) = (x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap());
        Self { x, y, z }
    }
}

impl Position3D {
    fn distance_squared(&self, other: &Position3D) -> u64 {
        let x_diff = self.x.abs_diff(other.x);
        let y_diff = self.y.abs_diff(other.y);
        let z_diff = self.z.abs_diff(other.z);

        // We could calculate the square root of this to get the actual distance,
        // but we don't need the actual distance downstream, just an ordering
        // between distances. The distance squared preserves that property,
        // and profiling shows that we save half of the runtime for part 1
        // (10ms -> 5ms) simply by skipping the square root calculation.
        x_diff.pow(2) + y_diff.pow(2) + z_diff.pow(2)
    }
}

#[derive(Debug)]
struct CircuitMap {
    // The ith entry maps to the ith JunctionBox in the ElectricalGrid.
    // Therefore, the length of this list matches exactly the number of boxes.
    // The ith value is a pointer to the jth JunctionBox, which means that
    // both boxes are connected in a circuit, where `i` is the descendant of `j`.
    // If the ith value is itself "i", then this junction box is the root of a circuit.
    parent_indices: Vec<usize>,
    // The ith entry maps to the ith JunctionBox in the ElectricalGrid.
    // Therefore, the length of this list matches exactl ythe number of boxes,
    // and in turn the length of `parent_indices`. The ith value corresponds to
    // the size of the circuit rooted at the ith JunctionBox. If the box is not the
    // root of a circuit, this will be set to 0.
    circuit_sizes: Vec<u32>,
}

impl CircuitMap {
    fn new(num_junction_boxes: usize) -> Self {
        // The 0th entry is initially its own circuit rooted at 0;
        // the 1th entry is initially its own circuit rooted at 1;
        // and so on.
        let parent_indices = Vec::from_iter(0..num_junction_boxes);
        // We initially have N circuits, each of size 1.
        let circuit_sizes = vec![1; num_junction_boxes];

        Self {
            parent_indices,
            circuit_sizes,
        }
    }

    // Walk the tree starting at `a`, until we find the root of its circuit.
    // The root is simply where the parent pointer points back onto itself.
    fn find_root(&mut self, mut a: usize) -> usize {
        let parents = &mut self.parent_indices;
        let mut parent = parents[a];

        while parent != a {
            a = parent;
            parent = parents[a];
        }

        parent
    }

    // Connects the ith JunctionBox with the jth JunctionBox into a shared circuit.
    // Specifically, we attach the root of `i` onto the root of `j`, or vice versa
    // depending on which of the two circuits is smaller (the smaller gets appended).
    // If both share the same root, then they are already in the same circuit, so we
    // do nothing.
    // Returns true when this connection causes all boxes to be fully connected in a
    // single circuit; if the circuit was already fully connected, or if it's not yet
    // fully connected, returns false.
    fn connect(&mut self, i: usize, j: usize) -> bool {
        let root_i = self.find_root(i);
        let root_j = self.find_root(j);

        if root_i == root_j {
            return false;
        }

        let circuit_size_i = self.circuit_sizes[root_i];
        let circuit_size_j = self.circuit_sizes[root_j];

        if circuit_size_i >= circuit_size_j {
            self.parent_indices[root_j] = root_i;
            self.circuit_sizes[root_i] += circuit_size_j;
            self.circuit_sizes[root_j] = 0;
        } else {
            self.parent_indices[root_i] = root_j;
            self.circuit_sizes[root_j] += circuit_size_i;
            self.circuit_sizes[root_i] = 0;
        }

        circuit_size_i + circuit_size_j == self.circuit_sizes.len() as u32
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd, Ord, Eq)]
struct JunctionPair {
    // The distance squared between the two (from -> to) junction boxes.
    distance_sq: u64,
    // Index of the first junction box in the `junction_boxes` list.
    from: usize,
    // Index of the second jucntion box in the `junction_boxes` list.
    to: usize,
}

#[derive(Debug)]
struct ElectricalGrid {
    junction_boxes: Vec<Position3D>,
    // Stores a min-heap of junction box pairs. Ordering is based on their
    // respective distance.
    ordered_junction_pairs: BinaryHeap<Reverse<JunctionPair>>,
    circuit_map: CircuitMap,
}

impl ElectricalGrid {
    fn new(file: &str) -> Self {
        let junction_boxes: Vec<_> = file.lines().map(Position3D::from).collect();
        let num_junction_boxes = junction_boxes.len();
        // The first junction box will pair with all other junction boxes: N-1.
        // The second junction box will pair with all other junction boxes, except the first one: N-2.
        // And so on...
        // So the number of pairs will be 1 + 2 + 3 + ... + (N-2) + (N-1). Which is just (N-1) * N / 2.
        //
        // Note that this is just for an optimization to allocate the right capacity from the start.
        let num_junction_pairs = (num_junction_boxes - 1) * num_junction_boxes / 2;
        let mut unordered_junction_pairs = Vec::with_capacity(num_junction_pairs);
        for from in 0..(num_junction_boxes - 1) {
            for to in (from + 1)..num_junction_boxes {
                let distance_sq = junction_boxes[from].distance_squared(&junction_boxes[to]);
                unordered_junction_pairs.push(Reverse(JunctionPair {
                    distance_sq,
                    from,
                    to,
                }));
            }
        }

        let ordered_junction_pairs = BinaryHeap::from(unordered_junction_pairs);
        let circuit_map = CircuitMap::new(num_junction_boxes);
        Self {
            junction_boxes,
            ordered_junction_pairs,
            circuit_map,
        }
    }

    // Goes through `num_extension_cables`, connecting junction boxes in ascending order of distance.
    // Returns the product of the three largest circuit sizes formed.
    fn connect_junction_boxes(mut self, num_extension_cables: usize) -> u32 {
        for _ in 0..num_extension_cables {
            let Reverse(junction_pair) = self.ordered_junction_pairs.pop().unwrap();
            self.circuit_map
                .connect(junction_pair.from, junction_pair.to);
        }

        let mut top_3_products = 1;
        let mut ordered_circuit_sizes = BinaryHeap::from(self.circuit_map.circuit_sizes);
        top_3_products *= ordered_circuit_sizes.pop().unwrap();
        top_3_products *= ordered_circuit_sizes.pop().unwrap();
        top_3_products *= ordered_circuit_sizes.pop().unwrap();

        top_3_products
    }

    // Connects junction boxes in ascending order of distance, and stops once all junction boxes are
    // connected into a single shared circuit.
    // Returns the product of the X coordinates of the two junction boxes that caused the circuit to
    // become fully connected
    fn connect_junction_boxes_until_fully_connected(mut self) -> u64 {
        loop {
            let Reverse(junction_pair) = self.ordered_junction_pairs.pop().unwrap();
            if self
                .circuit_map
                .connect(junction_pair.from, junction_pair.to)
            {
                return self.junction_boxes[junction_pair.from].x
                    * self.junction_boxes[junction_pair.to].x;
            }
        }
    }
}

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let electrical_grid = ElectricalGrid::new(file);
        let result = electrical_grid.connect_junction_boxes(1000);
        println!("The product of the size of the three largest circuits is {result}.");
    }

    fn solve_part2(file: &str) {
        let electrical_grid = ElectricalGrid::new(file);
        let result = electrical_grid.connect_junction_boxes_until_fully_connected();
        println!(
            "The product of the X coordinates of the two junction boxes forming a whole circuit is {result}."
        );
    }
}

generate_benchmark!(day08);
