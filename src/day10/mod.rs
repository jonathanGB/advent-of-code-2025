use good_lp::{Expression, ProblemVariables, Solution, SolverModel, constraint, microlp, variable};
use std::{collections::VecDeque, fmt::Debug};

use crate::{solver::Solver, utils::generate_benchmark};

const MAX_NUMBER_OF_LIGHTS: u8 = 10;

#[derive(Debug)]
struct LightsInstruction {
    // Represented as a bitset.
    lights: u16,
    // Each button is represented as a bitset. Light toggles are just XORs.
    buttons: Vec<u16>,
}

impl From<&str> for LightsInstruction {
    fn from(value: &str) -> Self {
        let (lights_diagram, buttons_and_joltage) = value.split_once(' ').unwrap();
        // Trim the opening and closing square brackets.
        let lights_diagram = &lights_diagram[1..lights_diagram.len() - 1];
        // We assert that all lights are represented by 10 bits or less.
        let num_lights = lights_diagram.len() as u8;
        assert!(num_lights <= MAX_NUMBER_OF_LIGHTS);

        let mut lights = 0;
        for i in lights_diagram
            .bytes()
            .enumerate()
            .filter_map(|(i, light)| (light == b'#').then_some(i))
        {
            let mask = 1 << i;
            lights |= mask;
        }

        let (buttons_diagram, _) = buttons_and_joltage.rsplit_once(' ').unwrap();
        let buttons = buttons_diagram
            .split_whitespace()
            .map(|button_diagram| {
                // Trim the opening and closing parentheses.
                let button_diagram = &button_diagram[1..button_diagram.len() - 1];
                let mut button = 0;

                for light in button_diagram
                    .split(',')
                    .map(|light| light.parse::<u16>().unwrap())
                {
                    let light_mask = 1 << light;
                    button |= light_mask;
                }
                button
            })
            .collect();

        Self { lights, buttons }
    }
}

impl LightsInstruction {
    fn consume(self) -> u32 {
        // Stores tuples of (light pattern | number of presses to get there).
        let mut generated_lights = VecDeque::from([(0, 0)]);
        // No visited light pattern has been explored at first, except the initial state.
        let mut visited_lights = [false; 1 << MAX_NUMBER_OF_LIGHTS];
        visited_lights[0] = true;

        while let Some((generated_light, num_presses)) = generated_lights.pop_front() {
            for button in &self.buttons {
                // Toggle the light by XOR'ing the button.
                let new_generated_light = generated_light ^ button;
                if new_generated_light == self.lights {
                    return num_presses + 1;
                }
                if visited_lights[new_generated_light as usize] {
                    continue;
                }
                visited_lights[new_generated_light as usize] = true;

                generated_lights.push_back((new_generated_light, num_presses + 1));
            }
        }

        unreachable!(
            "We must be able to generate the desired light pattern before exhausting all patterns!"
        )
    }
}

#[derive(Debug)]
struct JoltageInstruction {
    // For each light, stores the number of presses that must achieved to achieve the desired joltage.
    joltage: Vec<u16>,
    // For each button, we store a list of equal length as joltage, where each entry stores whether the
    // corresponding light is affected by pressing that button.
    buttons: Vec<Vec<bool>>,
}

impl From<&str> for JoltageInstruction {
    fn from(value: &str) -> Self {
        let (_, buttons_and_joltage) = value.split_once(' ').unwrap();
        let (buttons_diagram, joltage_diagram) = buttons_and_joltage.rsplit_once(' ').unwrap();

        // Trim the opening and closing curly braces.
        let joltage_diagram = &joltage_diagram[1..joltage_diagram.len() - 1];
        let joltage: Vec<_> = joltage_diagram
            .split(',')
            .map(|counter| counter.parse().unwrap())
            .collect();
        let num_lights = joltage.len();

        let buttons = buttons_diagram
            .split_whitespace()
            .map(|button_diagram| {
                // Trim the opening and closing parentheses.
                let button_diagram = &button_diagram[1..button_diagram.len() - 1];
                let mut button = vec![false; num_lights];

                for index in button_diagram
                    .split(',')
                    .map(|index| index.parse::<usize>().unwrap())
                {
                    button[index] = true;
                }
                button
            })
            .collect();

        Self { buttons, joltage }
    }
}

impl JoltageInstruction {
    // To find the minimal number of presses to satisfy the joltage requirements, we end up with a
    // system of linear equations (Ax=b) which may have more than one solution, but which we try to minimize.
    // We add constraints such that the number of presses must be non-negative integers.
    fn consume(self) -> u32 {
        let num_buttons = self.buttons.len();
        let num_lights = self.joltage.len();

        // Build the A matrix, which captures whether a joltage counter is incremented for each joltage light
        // and for each button.
        let mut a = vec![vec![0.0; num_buttons]; num_lights];
        for light in 0..num_lights {
            for button in 0..num_buttons {
                if self.buttons[button][light] {
                    a[light][button] = 1.0;
                }
            }
        }

        // Build the b vector, which is just the desired joltage.
        let b: Vec<_> = self
            .joltage
            .into_iter()
            .map(|counter| counter as f64)
            .collect();

        let mut vars = ProblemVariables::new();
        // The unknown x vector captures the number of presses per button. Each result must be a
        // non-negative integer.
        let x = vars.add_vector(variable().min(0.0).integer(), num_buttons);

        // Constraint is that it must solve Ax=b.
        let constraints = a.iter().zip(&b).map(|(row, &rhs)| {
            let lhs: Expression = row.iter().zip(&x).map(|(&c, &v)| c * v).sum();
            constraint!(lhs == rhs)
        });

        // Given all of these constraints, try to find a solution that minimizes the number of presses.
        let solution = vars
            .minimise(x.iter().sum::<Expression>())
            .using(microlp)
            .with_all(constraints)
            .solve()
            .unwrap();

        // Sum up all of the minimal amount of presses for each button.
        x.iter().map(|&v| solution.value(v).round() as u32).sum()
    }
}

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let total_num_button_presses: u32 = file
            .lines()
            .map(LightsInstruction::from)
            .map(LightsInstruction::consume)
            .sum();
        println!("Total number of button presses: {total_num_button_presses}");
    }

    fn solve_part2(file: &str) {
        let total_num_button_presses: u32 = file
            .lines()
            .map(JoltageInstruction::from)
            .map(JoltageInstruction::consume)
            .sum();
        println!("Total number of button presses: {total_num_button_presses}");
    }
}

generate_benchmark!(day10);
