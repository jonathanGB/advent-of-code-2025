use std::{println, str::Lines};

use crate::solver::Solver;

enum Op {
    Add,
    Multiply,
}

impl TryFrom<&str> for Op {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "+" => Ok(Self::Add),
            "*" => Ok(Self::Multiply),
            _ => Err(()),
        }
    }
}

struct Problem {
    numbers: Vec<u64>,
    op: Op,
}

impl Problem {
    fn new(op: Op) -> Self {
        Self {
            numbers: Vec::new(),
            op,
        }
    }

    fn default_with_size(size: usize, op: Op) -> Self {
        Self {
            numbers: vec![0; size],
            op,
        }
    }

    fn add_number(&mut self, number: u64) {
        self.numbers.push(number);
    }

    fn solve(&self) -> u64 {
        let numbers_it = self.numbers.iter();
        match self.op {
            Op::Add => numbers_it.sum(),
            Op::Multiply => numbers_it.product(),
        }
    }
}

trait Homework {
    fn problems(&self) -> impl Iterator<Item = &Problem>;

    fn solve(&self) -> u64 {
        self.problems().map(Problem::solve).sum()
    }
}

struct HorizontalHomework {
    problems: Vec<Problem>,
}

impl Homework for HorizontalHomework {
    fn problems(&self) -> impl Iterator<Item = &Problem> {
        self.problems.iter()
    }
}

impl HorizontalHomework {
    fn new(file: &str) -> Self {
        let mut lines = file.lines();
        let op_line = lines.next_back().unwrap();
        let mut problems: Vec<_> = op_line
            .split_whitespace()
            .map(|op| Problem::new(Op::try_from(op).unwrap()))
            .collect();

        for line in lines {
            for (number, problem) in line.split_whitespace().zip(&mut problems) {
                problem.add_number(number.parse().unwrap());
            }
        }

        Self { problems }
    }
}

struct VerticalHomework {
    problems: Vec<Problem>,
}

impl Homework for VerticalHomework {
    fn problems(&self) -> impl Iterator<Item = &Problem> {
        self.problems.iter()
    }
}

impl VerticalHomework {
    fn new(file: &str) -> Self {
        let mut lines = file.lines();
        let op_line = lines.next_back().unwrap();
        let mut problems = Self::get_init_problems(op_line);
        Self::build(lines, &mut problems);

        Self { problems }
    }

    fn build(lines: Lines<'_>, problems: &mut Vec<Problem>) {
        for line in lines {
            let mut line = line.as_bytes();
            for problem in problems.iter_mut() {
                // Fetch the substring that contains all the bytes relevant to the current problem.
                let num_digits = problem.numbers.len();
                let subline = &line[0..num_digits];

                for (number, curr_subline_byte) in problem.numbers.iter_mut().zip(subline) {
                    // If the current byte is not a digit (i.e. whitespace in this case), nothing to do.
                    if !curr_subline_byte.is_ascii_digit() {
                        continue;
                    }

                    // If it's a digit, then we shift the number to the left by one decimal place, and add the
                    // new digit at the end. Examples, assuming a new digit D:
                    //  * 0  -> D
                    //  * X  -> XD
                    //  * XY -> XYD
                    *number *= 10;
                    *number += (curr_subline_byte - b'0') as u64;
                }

                // We're done processing the digits on this line for a given problem, so we update the view into
                // the line to skip these processed digits. As well, we try to skip the empty character present
                // between problems. If this is the last problem of the line, we don't need to skip the extra
                // empty character -- there is none.
                line = if line.len() == num_digits {
                    &line[num_digits..]
                } else {
                    &line[num_digits + 1..]
                };
            }
        }
    }

    fn get_init_problems(op_line: &str) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut curr_num_operands = 0;
        let mut curr_op = Op::try_from(&op_line[0..=0]).unwrap();

        for i in 1..op_line.len() {
            match Op::try_from(&op_line[i..=i]) {
                // We have found a new op on the line, let's store the insights we have about the previous problem.
                Ok(op) => {
                    problems.push(Problem::default_with_size(curr_num_operands, curr_op));
                    curr_num_operands = 0;
                    curr_op = op;
                }
                Err(_) => {
                    curr_num_operands += 1;
                }
            }
        }

        // Corner case: the last problem still needs to be pushed, as we exited the previous loop before
        // we could push it. Note that its number of operands is off by one because the end-of-line character
        // is not included in `op_line`.
        problems.push(Problem::default_with_size(curr_num_operands + 1, curr_op));

        problems
    }
}

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        println!(
            "The grand horizontal total of all the solutions is {}",
            HorizontalHomework::new(file).solve()
        );
    }

    fn solve_part2(file: &str) {
        println!(
            "The grand vertical total of all the solutions is {}",
            VerticalHomework::new(file).solve()
        );
    }
}
