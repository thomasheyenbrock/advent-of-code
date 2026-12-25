use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

fn parse_char(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown program instruction {c}"),
    }
}

fn non_zero_distance(distance: i32) -> i32 {
    if distance == 0 { 6 } else { distance }
}

fn solver() -> (String, String) {
    let program = INPUT.trim().chars().map(parse_char).collect::<Vec<_>>();

    let mut distance = non_zero_distance(program[0]);

    for i in 1..program.len() {
        distance += non_zero_distance((program[i] - program[i - 1] + 6) % 6);
    }

    let mut count_per_color = vec![0; 6];

    for c in INPUT.trim().chars() {
        count_per_color[parse_char(c) as usize] += 1;
    }

    let mut color_counts = count_per_color
        .into_iter()
        .enumerate()
        .filter(|(_, count)| count > &0)
        .map(|(i, count)| (if i == 0 { 6 } else { i }, count))
        .collect::<Vec<_>>();
    color_counts.sort_by(|(i, _), (j, _)| j.cmp(i));

    let mut max_distance = if color_counts[0].0 == 6 {
        color_counts[0].1 * 6
    } else {
        color_counts[0].0 + (color_counts[0].1 - 1) * 6
    };

    for i in 1..color_counts.len() {
        max_distance +=
            ((6 + color_counts[i].0 - color_counts[i - 1].0) % 6) + (color_counts[i].1 - 1) * 6;
    }

    (distance.to_string(), max_distance.to_string())
}
