use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

type Position = (usize, usize);

struct Forest {
    width: usize,
    grid: Vec<Vec<bool>>,
    trees: Vec<Position>,
}

impl From<&str> for Forest {
    fn from(value: &str) -> Self {
        let mut trees = vec![];
        let grid = value
            .lines()
            .enumerate()
            .map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(|(col, c)| match c {
                        '#' => {
                            trees.push((row, col));
                            true
                        }
                        '.' => false,
                        _ => panic!("Invalid input {c}"),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        Self {
            width: grid[0].len(),
            grid,
            trees,
        }
    }
}

impl Forest {
    fn has_tree(&self, (row, col): Position) -> bool {
        self.grid[row][col]
    }
}

fn solver() -> (String, String) {
    let forest = Forest::from(INPUT);

    let mut true_squares = 0;
    let mut rotated_squares = 0;

    for tree in forest.trees.iter() {
        for other_tree in forest.trees.iter() {
            if other_tree.0 < tree.0 || other_tree.1 <= tree.1 {
                continue;
            }

            let diff_x = other_tree.1 - tree.1;
            let diff_y = other_tree.0 - tree.0;

            if tree.0 + diff_x < forest.width
                && tree.1 >= diff_y
                && forest.has_tree((tree.0 + diff_x, tree.1 - diff_y))
                && other_tree.0 + diff_x < forest.width
                && other_tree.1 >= diff_y
                && forest.has_tree((other_tree.0 + diff_x, other_tree.1 - diff_y))
            {
                if diff_y == 0 {
                    true_squares += 1;
                } else {
                    rotated_squares += 1;
                }
            }
        }
    }

    (
        true_squares.to_string(),
        (true_squares + rotated_squares).to_string(),
    )
}
