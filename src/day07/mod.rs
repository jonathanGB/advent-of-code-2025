use std::str::Lines;

use crate::solver::Solver;

#[derive(Debug)]
struct Beam {
    pos: usize,
    timelines: usize,
}

impl Beam {
    fn new(pos: usize, timelines: usize) -> Self {
        Beam { pos, timelines }
    }
}

#[derive(Debug)]
struct BeamCount {
    num_splits: usize,
    timelines: usize,
}

struct BeamManifold<'a> {
    lines: Lines<'a>,
    curr_beams: Vec<Beam>,
    next_beams: Vec<Beam>,
    splitters: Vec<usize>,
    splitter_index: Option<usize>,
    num_splits: usize,
}

impl<'a> BeamManifold<'a> {
    fn new(file: &'a str) -> Self {
        let mut lines = file.lines();
        let curr_beams = vec![Self::init_beam(&mut lines)];
        let next_beams = Vec::new();
        let splitters = Vec::new();
        let splitter_index = None;
        let num_splits = 0;

        Self {
            lines,
            curr_beams,
            next_beams,
            splitters,
            splitter_index,
            num_splits,
        }
    }

    // Finds the start beam (marked with `S`) on the first line, and returns its position.
    fn init_beam(lines: &mut Lines<'_>) -> Beam {
        let (init_beam_pos, _) = lines
            .next()
            .unwrap()
            .bytes()
            .enumerate()
            .find(|(_, entry)| *entry == b'S')
            .unwrap();

        Beam::new(init_beam_pos, 1)
    }

    fn count_beams(mut self) -> BeamCount {
        for line in self.lines {
            Self::init_row_splitters(line, &mut self.splitters, &mut self.splitter_index);

            // Going through the known beams left to right. This property is critical for how we
            // check colliding splitters, and how we merge beams downstream!
            for curr_beam in self.curr_beams.drain(..) {
                if Self::is_beam_facing_splitter(
                    &curr_beam,
                    &self.splitters,
                    &mut self.splitter_index,
                ) {
                    Self::propagate_split_beam(curr_beam, &mut self.next_beams);
                    self.num_splits += 1;
                    // Optimization:
                    // If we found a split, then the next beam will necessarily be to the right of
                    // this splitter. So we can proactively increment `splitter_index` to its next
                    // position.
                    *self.splitter_index.as_mut().unwrap() += 1;
                } else {
                    Self::propagate_unsplit_beam(curr_beam, &mut self.next_beams);
                }
            }

            // We have drained all the current beams, and propagated them (split or unsplit)
            // to the list of next beams. Swap them over for the possible next line in the manifold.
            std::mem::swap(&mut self.curr_beams, &mut self.next_beams);
        }

        BeamCount {
            num_splits: self.num_splits,
            timelines: self.curr_beams.iter().map(|beam| beam.timelines).sum(),
        }
    }

    /// Given a new line in the manifold, finds the location of all the splitters in that row.
    fn init_row_splitters(
        line: &str,
        splitters: &mut Vec<usize>,
        splitter_index: &mut Option<usize>,
    ) {
        splitters.clear();
        splitters.extend(
            line.bytes()
                .enumerate()
                .filter_map(|(pos, entry)| (entry == b'^').then_some(pos)),
        );

        *splitter_index = (!splitters.is_empty()).then_some(0);
    }

    /// Returns whether or not the given beam has a splitter at its exact position on the current row.
    /// This may need to iterate through numerous splitters left to right, until we find one that is at
    /// least at or to the right of the beam. When we do so, we increment the `splitter_index`.
    ///
    /// We don't need to scan all of the splitters, because we move from left to right over the beams. So
    /// the `splitter_index` helps us keep track of the subset of relevant splitters to look at.
    fn is_beam_facing_splitter(
        beam: &Beam,
        splitters: &[usize],
        splitter_index: &mut Option<usize>,
    ) -> bool {
        let Some(tentative_splitter_index) = splitter_index else {
            // There are no splitters left at or to the right of the beam in this row.
            return false;
        };

        while let Some(splitter_pos) = splitters.get(*tentative_splitter_index) {
            // This splitter is to the left of the beam. As we move from left to right over
            // the list of splitters and the list of beams, this doesn't eliminate the fact
            // that there might be a splitter at the same position as the beam. Increment
            // the splitter index by one, and try again.
            if *splitter_pos < beam.pos {
                *tentative_splitter_index += 1;
                continue;
            }

            // The splitter is either at the same position as the beam, or to its right.
            // We can now make a call as to whether the beam faces a splitter.
            return *splitter_pos == beam.pos;
        }

        // Splitter index is now out-of-bounds, so there are no splitters left to look at.
        // Remember that for next time.
        *splitter_index = None;
        false
    }

    /// Propagates to `next_beams` a beam going down to the left and to the right of the current beam.
    /// When propagating to the left, we check if there is already a "next" beam at that position.
    /// In that case, we merge these two beams by summing up their number of timelines.
    /// Note that we don't need to do that merge check for the right split, as it is impossible that
    /// `next_beams` currently holds a beam to the right (as we move left to right in-order).
    ///
    /// Assumes that `beam` is at a position > 0.
    fn propagate_split_beam(beam: Beam, next_beams: &mut Vec<Beam>) {
        // Propagating the left split.
        match next_beams.last_mut() {
            // Merge case: just update the number of timelines of that merged-into beam.
            Some(last_next_beam) if last_next_beam.pos == beam.pos - 1 => {
                last_next_beam.timelines += beam.timelines;
            }
            _ => {
                next_beams.push(Beam::new(beam.pos - 1, beam.timelines));
            }
        }

        // Propagating the right split.
        next_beams.push(Beam::new(beam.pos + 1, beam.timelines));
    }

    /// Propagates to `next_beams` a beam going straight down. When doing so, we check if there
    /// is already a "next" beam at that position. In that case, we merge these two beams by summing
    /// up their number of timelines.
    fn propagate_unsplit_beam(beam: Beam, next_beams: &mut Vec<Beam>) {
        match next_beams.last_mut() {
            // Merge case: just update the number of timelines of that merged-into beam.
            Some(last_next_beam) if last_next_beam.pos == beam.pos => {
                last_next_beam.timelines += beam.timelines;
            }
            _ => {
                next_beams.push(beam);
            }
        }
    }
}
pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let BeamCount { num_splits, .. } = BeamManifold::new(file).count_beams();
        println!("The beam is split a total of {num_splits} times.");
    }

    fn solve_part2(file: &str) {
        let BeamCount { timelines, .. } = BeamManifold::new(file).count_beams();
        println!("The beam is spread across {timelines} timelines.");
    }
}
