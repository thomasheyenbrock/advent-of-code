use std::collections::HashMap;

use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

fn solver() -> (String, String) {
    let mut count_per_id = HashMap::new();

    for line in INPUT.lines() {
        let id = line
            .parse::<i32>()
            .expect("Each line in input must be a number");
        let current = count_per_id.get(&id).unwrap_or(&0);
        count_per_id.insert(id, current + 1);
    }

    let mut counts_and_ids = count_per_id.into_iter().collect::<Vec<_>>();
    counts_and_ids.sort_by(|(_, first_count), (_, second_count)| first_count.cmp(second_count));

    let top_three = counts_and_ids
        .iter()
        .rev()
        .take(3)
        .fold(1, |prod, (id, _)| prod * id);
    let bottom_three = counts_and_ids
        .iter()
        .take(3)
        .fold(1, |prod, (id, _)| prod * id);

    (top_three.to_string(), bottom_three.to_string())
}
