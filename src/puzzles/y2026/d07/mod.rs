use std::{collections::HashSet, fmt::Display};

use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

struct EquationSystem {
    variables: Vec<String>,
    coefficients: Vec<Vec<i64>>,
    values: Vec<(i64, i64)>,
}

impl From<&str> for EquationSystem {
    fn from(value: &str) -> Self {
        let equations = value
            .lines()
            .map(|line| {
                let mut iter = line.split(" ");

                let name = iter.next().expect("Variable name is missing").to_string();

                // Second word is always "is"
                iter.next().expect("Incomplete variable definition");

                let rest = iter.collect::<Vec<_>>();

                (name, WrittenEquation::from(rest))
            })
            .collect::<Vec<_>>();

        let variables = {
            let mut variables = HashSet::new();
            for (name, equation) in equations.iter() {
                variables.insert(name.clone());
                match equation {
                    WrittenEquation::Exact { .. } => {}
                    WrittenEquation::Diff { other, .. } => {
                        variables.insert(other.clone());
                    }
                    WrittenEquation::Between { other_1, other_2 } => {
                        variables.insert(other_1.clone());
                        variables.insert(other_2.clone());
                    }
                }
            }

            variables.remove("SHOVEL");
            variables.remove("X");

            let mut variables = variables.into_iter().collect::<Vec<_>>();
            variables.sort();
            variables.push("SHOVEL".to_string());
            variables.push("X".to_string());

            variables
        };

        let variable_count = variables.len();
        let mut coefficients = vec![];
        let mut values = vec![];

        for (name, written_equation) in equations {
            match written_equation {
                WrittenEquation::Exact { value } => {
                    // name = value
                    let mut coefficient_vec = vec![0; variable_count];
                    coefficient_vec[variables.iter().position(|var| var == &name).unwrap()] = 1;
                    coefficients.push(coefficient_vec);
                    values.push(value);
                }
                WrittenEquation::Diff { other, diff } => {
                    // name = other + diff  <=>  name - other = diff
                    let mut coefficient_vec = vec![0; variable_count];
                    coefficient_vec[variables.iter().position(|var| var == &name).unwrap()] = 1;
                    coefficient_vec[variables.iter().position(|var| var == &other).unwrap()] = -1;
                    coefficients.push(coefficient_vec);
                    values.push(diff);
                }
                WrittenEquation::Between { other_1, other_2 } => {
                    // name = (other_1 + other_2) / 2  <=>  2*name - other_1 - other2 = 0
                    let mut coefficient_vec = vec![0; variable_count];
                    coefficient_vec[variables.iter().position(|var| var == &name).unwrap()] = 2;
                    coefficient_vec[variables.iter().position(|var| var == &other_1).unwrap()] = -1;
                    coefficient_vec[variables.iter().position(|var| var == &other_2).unwrap()] = -1;
                    coefficients.push(coefficient_vec);
                    values.push((0, 0));
                }
            }
        }

        Self {
            variables,
            coefficients,
            values,
        }
    }
}

impl EquationSystem {
    fn solve(&mut self) {
        // Null out all coefficients below the diagnoal
        let mut col = 0;
        let mut start_from_row = 0;
        while col < self.variables.len() {
            // Find the first row that is not null
            let first_non_null_row = match {
                let mut row = start_from_row;

                while row < self.coefficients.len() {
                    if self.coefficients[row][col] != 0 {
                        break;
                    } else {
                        row += 1;
                    }
                }

                if row == self.coefficients.len() {
                    None
                } else {
                    Some(row)
                }
            } {
                Some(row) => row,
                None => {
                    col += 1;
                    continue;
                }
            };

            // If that row is not already the first row, switch them
            if first_non_null_row != start_from_row {
                self.swap_rows(first_non_null_row, start_from_row);
            }

            // Make sure the coefficient is positive
            if self.coefficients[start_from_row][col] < 0 {
                self.multiply_row(start_from_row, -1);
            }

            // Null out all remaining rows
            let divisor = self.coefficients[start_from_row][col];
            for row in start_from_row + 1..self.coefficients.len() {
                // Make sure it's a multiple of the top row
                if self.coefficients[row][col] % divisor != 0 {
                    self.multiply_row(row, divisor);
                }

                self.add_row(
                    row,
                    start_from_row,
                    self.coefficients[row][col] / divisor * -1,
                );
            }

            start_from_row += 1;
            col += 1;
        }
    }

    fn swap_rows(&mut self, a: usize, b: usize) {
        self.coefficients.swap(a, b);
        self.values.swap(a, b);
    }

    fn multiply_row(&mut self, row: usize, factor: i64) {
        for col in 0..self.variables.len() {
            self.coefficients[row][col] *= factor;
        }
        self.values[row] = (self.values[row].0 * factor, self.values[row].1 * factor);
    }

    fn add_row(&mut self, row: usize, other_row: usize, factor: i64) {
        for col in 0..self.variables.len() {
            self.coefficients[row][col] += self.coefficients[other_row][col] * factor;
        }
        self.values[row] = (
            self.values[row].0 + self.values[other_row].0 * factor,
            self.values[row].1 + self.values[other_row].1 * factor,
        );
    }
}

impl Display for EquationSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n", self.variables.join("\t"))?;
        for i in 0..self.coefficients.len() {
            write!(
                f,
                "{}\t| {},{}\n",
                self.coefficients[i]
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\t"),
                self.values[i].0,
                self.values[i].1
            )?;
        }
        write!(f, "\n")
    }
}

#[derive(Clone)]
enum WrittenEquation {
    Exact { value: (i64, i64) },
    Diff { other: String, diff: (i64, i64) },
    Between { other_1: String, other_2: String },
}

impl From<Vec<&str>> for WrittenEquation {
    fn from(value: Vec<&str>) -> Self {
        let mut iter = value.into_iter();

        match iter.next().expect("Incomplete variable definition") {
            "at" => {
                let position = iter.next().expect("Incomplete at definition");
                let mut iter = position.split(",");
                let x = iter
                    .next()
                    .and_then(|n| n.parse::<i64>().ok())
                    .expect("Invalid at definition");
                let y = iter
                    .next()
                    .and_then(|n| n.parse::<i64>().ok())
                    .expect("Invalid at definition");
                Self::Exact { value: (x, y) }
            }
            "between" => {
                let other_1 = iter
                    .next()
                    .expect("Incomplete between definition")
                    .to_string();
                iter.next().expect("Incomplete between definition");
                let other_2 = iter
                    .next()
                    .expect("Incomplete between definition")
                    .to_string();
                Self::Between { other_1, other_2 }
            }
            diff => {
                let mut diff_iter = diff.split(",");
                let x = diff_iter
                    .next()
                    .and_then(|n| n.parse::<i64>().ok())
                    .expect("Invalid diff definition");
                let y = diff_iter
                    .next()
                    .and_then(|n| n.parse::<i64>().ok())
                    .expect("Invalid diff definition");

                iter.next().expect("Incomplete diff definition");
                let other = iter.next().expect("Incomplete diff definition").to_string();
                Self::Diff {
                    other,
                    diff: (x, y),
                }
            }
        }
    }
}

fn solver() -> (String, String) {
    let mut equation_system = EquationSystem::from(INPUT);
    equation_system.solve();

    // SHOVEL
    let second_last_row = equation_system.coefficients.len() - 2;
    for col in 0..equation_system.variables.len() {
        if col != equation_system.variables.len() - 2 {
            assert_eq!(equation_system.coefficients[second_last_row][col], 0);
        }
    }
    let divisor = equation_system.coefficients[equation_system.coefficients.len() - 2]
        [equation_system.variables.len() - 2];
    let shovel = equation_system.values[equation_system.coefficients.len() - 2];
    let shovel = (shovel.0 / divisor, shovel.1 / divisor);

    // X
    let last_row = equation_system.coefficients.len() - 1;
    for col in 0..equation_system.variables.len() {
        if col != equation_system.variables.len() - 1 {
            assert_eq!(equation_system.coefficients[last_row][col], 0);
        }
    }
    let divisor = equation_system.coefficients[equation_system.coefficients.len() - 1]
        [equation_system.variables.len() - 1];
    let x = equation_system.values[equation_system.coefficients.len() - 1];
    let x = (x.0 / divisor, x.1 / divisor);

    (
        format!("{},{}", shovel.0, shovel.1).to_string(),
        format!("{},{}", x.0, x.1).to_string(),
    )
}
