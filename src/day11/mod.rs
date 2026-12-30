use std::{
    cell::Cell,
    iter::Sum,
    mem::swap,
    ops::{Add, AddAssign},
};

use hashbrown::HashMap;

use crate::{solver::Solver, utils::generate_benchmark};

const YOU_DEVICE: &str = "you";
const OUT_DEVICE: &str = "out";
const SVR_DEVICE: &str = "svr";
const DAC_DEVICE: &str = "dac";
const FFT_DEVICE: &str = "fft";

/// Counts how many paths start from this device and reach `OUT_DEVICE`.
/// The count is partitioned into four: the number of paths crossing at some point
/// (including this device) DAC but not FFT, likewise for FFT, the number of paths
/// crossing both DAC and FFT, and the number of paths crossing neither.
#[derive(Clone, Copy, Debug, Default)]
struct OutpathCount {
    traversing_only_dac: u64,
    traversing_only_fft: u64,
    traversing_both: u64,
    traversing_neither: u64,
}

impl OutpathCount {
    fn total(&self) -> u64 {
        self.traversing_only_dac
            + self.traversing_only_fft
            + self.traversing_both
            + self.traversing_neither
    }
}

impl Add for OutpathCount {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}

impl AddAssign for OutpathCount {
    fn add_assign(&mut self, rhs: Self) {
        self.traversing_only_dac += rhs.traversing_only_dac;
        self.traversing_only_fft += rhs.traversing_only_fft;
        self.traversing_both += rhs.traversing_both;
        self.traversing_neither += rhs.traversing_neither;
    }
}

impl Sum for OutpathCount {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), Add::add)
    }
}

struct DeviceState<'a> {
    outputs: Vec<&'a str>,
    /// Caches how many paths traverse this device and reach `OUT_DEVICE`.
    /// By default, this is set to None. Once this is set, it means we have
    /// visited all of the device's outputs, so we never have to traverse again the
    /// subgraph rooted at this device.
    /// We store this in a Cell so that we can efficiently get and set the count
    /// whilst holding a shared reference. We could have opted for storing the cached counts
    /// in a distinct map to avoid the Cell layer, but that seemed less efficient (more lookups
    /// and less spatial locality).
    outpath_count: Cell<Option<OutpathCount>>,
}

struct Rack<'a> {
    devices: HashMap<&'a str, DeviceState<'a>>,
}

impl<'a> Rack<'a> {
    fn new(file: &'a str) -> Self {
        let mut devices = HashMap::new();
        for line in file.lines() {
            let (device, outputs) = line.split_once(": ").unwrap();
            let outputs = outputs.split_whitespace().collect();
            let device_state = DeviceState {
                outputs,
                outpath_count: Cell::new(None),
            };
            devices.insert(device, device_state);
        }

        Self { devices }
    }

    /// Dynamic programming solution using DFS for postorder traversal.
    /// The goal is to bubble up how many paths reach `OUT_DEVICE`, where the count is
    /// partitioned to keep track of the paths crossing the DAC and FFT devices, or neither.
    /// We cache this information in the graph node itself during the postorder traversal step.
    /// Simply, the number of paths at a given point is equal to the sum of the paths for all its
    /// children (outputs) nodes.
    /// As the count bubbles up, the counts might shift around partitions. For instance, if the current
    /// device is DAC, then the count of paths traversing DAC is equal to the count of paths traversing
    /// neither -- the latter now being zero. Similarly, the count of paths traversing FFT only is shifted
    /// to the count of paths traversing both.
    /// This assumes that the graph is acyclic, otherwise the number of paths is infinite.
    fn count_paths(&self, device: &str) -> OutpathCount {
        // Recursive end case.
        if device == OUT_DEVICE {
            return OutpathCount {
                traversing_only_dac: 0,
                traversing_only_fft: 0,
                traversing_both: 0,
                traversing_neither: 1,
            };
        }

        let device_state = self.devices.get(device).unwrap();
        // The subgraph's count is cached, just bubble it up without retraversing.
        if let Some(outpath_count) = device_state.outpath_count.get() {
            return outpath_count;
        }

        // The count is equal to the sum of counts of all the children, with the caveat that our
        // partitioned accounting might need to shift counts around.
        let mut new_outpath_count: OutpathCount = device_state
            .outputs
            .iter()
            .map(|output| self.count_paths(output))
            .sum();

        if device == DAC_DEVICE {
            // If there are no cycles, then the subgraph rooted at this DAC node cannot already have
            // visited DAC.
            assert!(new_outpath_count.traversing_only_dac == 0);
            assert!(new_outpath_count.traversing_both == 0);

            swap(
                &mut new_outpath_count.traversing_only_dac,
                &mut new_outpath_count.traversing_neither,
            );
            swap(
                &mut new_outpath_count.traversing_both,
                &mut new_outpath_count.traversing_only_fft,
            );
        } else if device == FFT_DEVICE {
            // If there are no cycles, then the subgraph rooted at this FFT node cannot already have
            // visited FFT.
            assert!(new_outpath_count.traversing_only_fft == 0);
            assert!(new_outpath_count.traversing_both == 0);

            swap(
                &mut new_outpath_count.traversing_only_fft,
                &mut new_outpath_count.traversing_neither,
            );
            swap(
                &mut new_outpath_count.traversing_both,
                &mut new_outpath_count.traversing_only_dac,
            );
        }

        // Cache the updated count in the graph itself.
        device_state.outpath_count.set(Some(new_outpath_count));
        new_outpath_count
    }
}

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let rack = Rack::new(file);
        let outpath_count = rack.count_paths(YOU_DEVICE);
        println!("{:?}", outpath_count.total());
    }

    fn solve_part2(file: &str) {
        let rack = Rack::new(file);
        let outpath_count = rack.count_paths(SVR_DEVICE);
        println!("{:?}", outpath_count.traversing_both);
    }
}

generate_benchmark!(day11);
