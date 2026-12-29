use std::ops::Range;

use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

// HOW I SOLVED IT
//
// abcde       | init_seed_len = 5
// a           | bucket=0,  range=5..6   = init_seed_len+0..init_seed_len+1   = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// cb          | bucket=1,  range=6..8   = init_seed_len+1..init_seed_len+3   = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// edc         | bucket=2,  range=8..11  = init_seed_len+3..init_seed_len+6   = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// caed        | bucket=3,  range=11..15 = init_seed_len+6..init_seed_len+10  = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// ebcae       | bucket=4,  range=15..20 = init_seed_len+10..init_seed_len+15 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// cdebca      | bucket=5,  range=20..26 = init_seed_len+15..init_seed_len+21 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// accdebc     | bucket=6,  range=26..33 = init_seed_len+21..init_seed_len+28 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// deaccdeb    | bucket=7,  range=33..41 = init_seed_len+28..init_seed_len+36 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// bedeaccde   | bucket=8,  range=41..50 = init_seed_len+36..init_seed_len+45 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// acbedeaccd  | bucket=9,  range=50..60 = init_seed_len+45..init_seed_len+55 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
// ceacbedeacc | bucket=10, range=60..71 = init_seed_len+55..init_seed_len+66 = init_seed_len+bucket*(bucket+1)/2..init_seed_len+(bucket+1)*(bucket+2)/2
//
// char[init_seed_len+bucket*(bucket+1)/2 + i] = char[2*bucket - i] for i in 0..=bucket
//
// i want to know char[x], so given the number x which bucket is it in?
// find bucket so that
//   init_seed_len + bucket*(bucket+1)/2 <= x < init_seed_len + (bucket+1)*(bucket+2)/2
//   bucket*(bucket+1)/2 <= x - init_seed_len < (bucket+1)*(bucket+2)/2
//
// i think the solution here is something like solving the equation on the left and using that combined with rounding up/down for an actual formula
//   bucket*(bucket+1) = 2 * (x - init_seed_len)
//   bucket^2 + bucket - 2 * (x - init_seed_len) = 0
//   a = 1, b = 1, c = -2(x-init_seed_len)
//   solutions = (-b +- sqrt(b^2 - 4ac)) / 2a
//             = (-1 +- sqrt(1 - 4 * 1 * -2(x-init_seed_len))) / 2
//             = -0.5 +- sqrt(1 + 8(x-init_seed_len)) / 2
//   only consider positive solution, so
//   solution = sqrt(1 + 8(x-init_seed_len)) / 2 - 0.5
//   plot this for a bunch of values x>=init_seed_len:
//     x   bucket  solution
//     5   0       sqrt(1 + 8(5-5)) / 2 - 0.5  = 0
//     6   1       sqrt(1 + 8(6-5)) / 2 - 0.5  = 1
//     7   1       sqrt(1 + 8(7-5)) / 2 - 0.5  = 1,5615528128
//     8   2       sqrt(1 + 8(8-5)) / 2 - 0.5  = 2
//     9   2       sqrt(1 + 8(9-5)) / 2 - 0.5  = 2,3722813233
//     10  2       sqrt(1 + 8(10-5)) / 2 - 0.5 = 2,7015621187
//     11  3       sqrt(1 + 8(11-5)) / 2 - 0.5 = 3
//     12  3       sqrt(1 + 8(12-5)) / 2 - 0.5 = 3,2749172176
//     13  3       sqrt(1 + 8(13-5)) / 2 - 0.5 = 3,5311288741
//     14  3       sqrt(1 + 8(14-5)) / 2 - 0.5 = 3,7720018727
//     15  4       sqrt(1 + 8(15-5)) / 2 - 0.5 = 4
//     16  4       sqrt(1 + 8(16-5)) / 2 - 0.5 = 4,216990566
//     17  4       sqrt(1 + 8(17-5)) / 2 - 0.5 = 4,4244289009
//     18  4       sqrt(1 + 8(18-5)) / 2 - 0.5 = 4,623475383
//     19  4       sqrt(1 + 8(19-5)) / 2 - 0.5 = 4,8150729064
//     20  5       sqrt(1 + 8(20-5)) / 2 - 0.5 = 5
//     21  5       sqrt(1 + 8(21-5)) / 2 - 0.5 = 5,1789083458
//
// so for a given x we can compute its bucket using
//   bucket = floor(sqrt(1 + 8(x-init_seed_len))/2 - 1/2)
//
// once we know the bucket, we can compute the index of the number in the bucket
//   x = init_seed_len + bucket*(bucket+1)/2 + i
//   i = x - init_seed_len - bucket*(bucket+1)/2
//
// now that we know bucket and i, we know that char[x] = char[2*bucket - i]
// so take the new x = 2*bucket - i and repeat until x < init_seed_len

const PART_2: usize = 100_000_000_000_000;

fn parse_input(value: &str) -> (String, usize, usize) {
    let mut iter = value.lines();
    let seed = iter.next().expect("Missing seed")[6..].to_string();
    let start = iter.next().expect("Missing start")[16..]
        .parse::<usize>()
        .expect("Invalid start");
    let length = iter.next().expect("Missing length")[17..]
        .parse::<usize>()
        .expect("Invalid length");
    (seed, start, length)
}

fn compute_char(seed: &str, index: usize) -> &str {
    if index < seed.len() {
        return &seed[index..index + 1];
    }

    let bucket = (((1 + 8 * (index - seed.len())) as f64).sqrt() / 2f64 - 0.5) as usize;
    let i = index - seed.len() - bucket * (bucket + 1) / 2;
    compute_char(seed, 2 * bucket - i)
}

fn compute_range(seed: &str, range: Range<usize>) -> String {
    range
        .map(|i| compute_char(seed, i))
        .collect::<Vec<_>>()
        .join("")
}

fn solver() -> (String, String) {
    let (seed, start, length) = parse_input(INPUT);

    let part_1 = compute_range(&seed, start - 1..start - 1 + length);
    let part_2 = compute_range(&seed, start - 1 + PART_2..start - 1 + PART_2 + length);

    (part_1, part_2)
}
