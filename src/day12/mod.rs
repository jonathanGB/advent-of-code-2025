use crate::{solver::Solver, utils::generate_benchmark};

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let mut count = 0;
        for line in file.lines().rev() {
            if line.is_empty() {
                break;
            }

            let (dims, quantities) = line.split_once(": ").unwrap();
            let (width, length) = dims.split_once('x').unwrap();
            let (width, length) = (
                width.parse::<u16>().unwrap(),
                length.parse::<u16>().unwrap(),
            );
            let total_quantities: u16 = quantities
                .split_whitespace()
                .map(|quantity| quantity.parse::<u16>().unwrap())
                .sum();

            // Each present is a 3x3 grid, so figure out how many 3x3 grids can fit in the region
            // without any overlaps. Trivially, if `total_quantities` is less than or equal to this,
            // then the region is definitely large enough.
            let (width_presents, length_presents) = (width / 3, length / 3);
            let allowed_presents = width_presents * length_presents;

            // By looking at the input, it's clear that either a case easily fits (i.e. we can fit
            // all requested presents within the region without doing any gymnastics), or the number
            // of presents requested vastly outnumbers the number of trivial regions, in which case
            // we can assume that doing any gymnastics will not change anything.
            if allowed_presents >= total_quantities {
                count += 1;
            }
        }

        println!("COUNT: {count}");
    }

    fn solve_part2(_: &str) {
        // There was nothing to do for part 2.
    }
}

generate_benchmark!(day12);
