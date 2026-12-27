use std::collections::{HashMap, HashSet, hash_map::Entry};

use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

const EXPECTED_COORDINATES_FOR_ID_1: (usize, usize) = (47, 30);
const EXPECTED_COORDINATES_FOR_ID_2: (usize, usize) = (29, 59);
const EXPECTED_COORDINATES_FOR_ID_3: (usize, usize) = (56, 35);

fn ids_with_neighbor_count(neighbors: &HashMap<u32, HashSet<u32>>, count: usize) -> HashSet<u32> {
    neighbors
        .iter()
        .filter_map(|(key, value)| (value.len() == count).then_some(*key))
        .collect::<HashSet<_>>()
}

fn remove_node(neighbors: &mut HashMap<u32, HashSet<u32>>, id: &u32) {
    neighbors.remove(id);
    for value in neighbors.values_mut() {
        value.remove(id);
    }
}

fn parse_input(value: &str) -> HashMap<u32, HashSet<u32>> {
    let mut neighbors = HashMap::new();

    for line in value.lines() {
        let mut iter = line.split("-");
        let from = iter
            .next()
            .and_then(|n| n.parse::<u32>().ok())
            .expect("Invalid from");
        let to = iter
            .next()
            .map(|n| {
                n.split(",")
                    .map(|m| m.parse::<u32>().expect("Invalid number"))
                    .collect::<Vec<_>>()
            })
            .expect("Invalid to");

        for to in to {
            match neighbors.entry(from) {
                Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert(HashSet::from([to]));
                }
                Entry::Occupied(mut occupied_entry) => {
                    occupied_entry.get_mut().insert(to);
                }
            }

            match neighbors.entry(to) {
                Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert(HashSet::from([from]));
                }
                Entry::Occupied(mut occupied_entry) => {
                    occupied_entry.get_mut().insert(from);
                }
            }
        }
    }

    neighbors
}

fn parse_outline(mut neighbors: HashMap<u32, HashSet<u32>>) -> Vec<Vec<Option<u32>>> {
    let corners = ids_with_neighbor_count(&neighbors, 2);
    assert_eq!(corners.len(), 4);
    let starting_corner = *corners.iter().next().unwrap();

    for id in ids_with_neighbor_count(&neighbors, 4) {
        remove_node(&mut neighbors, &id);
    }
    for value in neighbors.values() {
        assert_eq!(value.len(), 2);
    }

    let mut list = vec![starting_corner];
    let mut next_id = Some(
        *neighbors
            .get(&starting_corner)
            .unwrap()
            .iter()
            .next()
            .unwrap(),
    );
    remove_node(&mut neighbors, &starting_corner);

    while let Some(next) = next_id {
        list.push(next);
        next_id = neighbors
            .get(&next)
            .unwrap()
            .iter()
            .next()
            .map(ToOwned::to_owned);
        remove_node(&mut neighbors, &next);
    }
    assert!(neighbors.is_empty());
    assert_eq!(list.len() % 4, 0);

    let square_size = list.len() / 4 + 1;

    let mut grid = vec![vec![None; square_size]; square_size];
    for i in 0..square_size {
        grid[0][i] = Some(list[i]);
    }
    for i in 1..square_size {
        grid[i][square_size - 1] = Some(list[i + square_size - 1]);
    }
    for i in 1..square_size {
        grid[square_size - 1][square_size - 1 - i] = Some(list[i + 2 * square_size - 2]);
    }
    for i in 1..square_size - 1 {
        grid[square_size - 1 - i][0] = Some(list[i + 3 * square_size - 3]);
    }

    grid
}

fn get_exactly_one_with_neighbors(neighbors: &HashMap<u32, HashSet<u32>>, with: &[u32]) -> u32 {
    let candidates = neighbors
        .iter()
        .filter_map(|(key, value)| {
            (value.len() == 4 && with.iter().all(|id| value.contains(id))).then_some(key)
        })
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    *candidates.into_iter().next().unwrap()
}

fn fill_grid(
    mut grid: Vec<Vec<Option<u32>>>,
    mut neighbors: HashMap<u32, HashSet<u32>>,
) -> Vec<Vec<u32>> {
    let square_size = grid.len();
    let iterations = (grid.len() - 1) / 2;

    for i in 1..iterations + 1 {
        // Fill corners
        grid[i][i] = Some(get_exactly_one_with_neighbors(
            &neighbors,
            &[grid[i - 1][i].unwrap(), grid[i][i - 1].unwrap()],
        ));
        grid[i][square_size - 1 - i] = Some(get_exactly_one_with_neighbors(
            &neighbors,
            &[
                grid[i - 1][square_size - 1 - i].unwrap(),
                grid[i][square_size - 1 - i + 1].unwrap(),
            ],
        ));
        grid[square_size - 1 - i][square_size - 1 - i] = Some(get_exactly_one_with_neighbors(
            &neighbors,
            &[
                grid[square_size - 1 - i + 1][square_size - 1 - i].unwrap(),
                grid[square_size - 1 - i][square_size - 1 - i + 1].unwrap(),
            ],
        ));
        grid[square_size - 1 - i][i] = Some(get_exactly_one_with_neighbors(
            &neighbors,
            &[
                grid[square_size - 1 - i][i - 1].unwrap(),
                grid[square_size - 1 - i + 1][i].unwrap(),
            ],
        ));

        // Fill top row
        for j in i + 1..square_size - 1 - i {
            grid[i][j] = Some(get_exactly_one_with_neighbors(
                &neighbors,
                &[grid[i - 1][j].unwrap()],
            ));
        }

        // Fill right col
        for j in i + 1..square_size - 1 - i {
            grid[j][square_size - 1 - i] = Some(get_exactly_one_with_neighbors(
                &neighbors,
                &[grid[j][square_size - 1 - i + 1].unwrap()],
            ));
        }

        // Fill bottom row
        for j in i + 1..square_size - 1 - i {
            grid[square_size - 1 - i][j] = Some(get_exactly_one_with_neighbors(
                &neighbors,
                &[grid[square_size - 1 - i + 1][j].unwrap()],
            ));
        }

        // Fill left col
        for j in i + 1..square_size - 1 - i {
            grid[j][i] = Some(get_exactly_one_with_neighbors(
                &neighbors,
                &[grid[j][i - 1].unwrap()],
            ));
        }

        // Remove the nodes that made up the previous outline
        let mut to_remove = HashSet::new();
        for j in i - 1..square_size - i + 1 {
            to_remove.insert(grid[i - 1][j].unwrap());
            to_remove.insert(grid[j][square_size - i].unwrap());
            to_remove.insert(grid[square_size - i][j].unwrap());
            to_remove.insert(grid[j][i - 1].unwrap());
        }

        for id in to_remove {
            remove_node(&mut neighbors, &id);
        }
    }

    grid.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|cell| cell.unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

fn rotate(grid: Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let square_size = grid.len();
    let mut new_grid = vec![vec![0; square_size]; square_size];

    for i in 0..square_size {
        for j in 0..square_size {
            new_grid[j][square_size - 1 - i] = grid[i][j]
        }
    }

    new_grid
}

fn mirror(grid: Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let square_size = grid.len();
    let mut new_grid = vec![vec![0; square_size]; square_size];

    for i in 0..square_size {
        for j in 0..square_size {
            new_grid[j][i] = grid[i][j]
        }
    }

    new_grid
}

fn coordinates_of_id(grid: &Vec<Vec<u32>>, id: &u32) -> (usize, usize) {
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if cell == id {
                return (i, j);
            }
        }
    }

    panic!("Unknown id {id}")
}

fn coordinate_diff(c1: (usize, usize), c2: (usize, usize)) -> (isize, isize) {
    (c2.0 as isize - c1.0 as isize, c2.1 as isize - c1.1 as isize)
}

fn solver() -> (String, String) {
    let neighbors = parse_input(INPUT);
    let sparse_grid = parse_outline(neighbors.clone());
    let mut grid = fill_grid(sparse_grid, neighbors);

    let square_size = grid.len();
    let center_id = grid[(square_size - 1) / 2][(square_size - 1) / 2];

    let expected_diff_between_1_and_2 =
        coordinate_diff(EXPECTED_COORDINATES_FOR_ID_1, EXPECTED_COORDINATES_FOR_ID_2);
    let expected_diff_between_1_and_3 =
        coordinate_diff(EXPECTED_COORDINATES_FOR_ID_1, EXPECTED_COORDINATES_FOR_ID_3);
    let expected_diff_between_2_and_3 =
        coordinate_diff(EXPECTED_COORDINATES_FOR_ID_2, EXPECTED_COORDINATES_FOR_ID_3);

    let mut found_orientation = false;

    for _ in 0..4 {
        let id_1_coordinates = coordinates_of_id(&grid, &1);
        let id_2_coordinates = coordinates_of_id(&grid, &2);
        let diff_between_1_and_2 = coordinate_diff(id_1_coordinates, id_2_coordinates);
        if diff_between_1_and_2 == expected_diff_between_1_and_2 {
            found_orientation = true;
            break;
        }
        grid = rotate(grid);
    }

    if !found_orientation {
        grid = mirror(grid);

        for _ in 0..4 {
            let id_1_coordinates = coordinates_of_id(&grid, &1);
            let id_2_coordinates = coordinates_of_id(&grid, &2);
            let diff_between_1_and_2 = coordinate_diff(id_1_coordinates, id_2_coordinates);
            if diff_between_1_and_2 == expected_diff_between_1_and_2 {
                break;
            }
            grid = rotate(grid);
        }
    }

    let id_1_coordinates = coordinates_of_id(&grid, &1);
    let id_2_coordinates = coordinates_of_id(&grid, &2);
    let id_3_coordinates = coordinates_of_id(&grid, &3);
    let diff_between_1_and_2 = coordinate_diff(id_1_coordinates, id_2_coordinates);
    let diff_between_1_and_3 = coordinate_diff(id_1_coordinates, id_3_coordinates);
    let diff_between_2_and_3 = coordinate_diff(id_2_coordinates, id_3_coordinates);
    assert_eq!(diff_between_1_and_2, expected_diff_between_1_and_2);
    assert_eq!(diff_between_1_and_3, expected_diff_between_1_and_3);
    assert_eq!(diff_between_2_and_3, expected_diff_between_2_and_3);

    let translate = (
        EXPECTED_COORDINATES_FOR_ID_1.0 as isize - id_1_coordinates.0 as isize,
        EXPECTED_COORDINATES_FOR_ID_1.1 as isize - id_1_coordinates.1 as isize,
    );
    let id_2026_coordinates = coordinates_of_id(&grid, &2026);
    let id_2026_coordinates = (
        id_2026_coordinates.0 as isize + translate.0,
        id_2026_coordinates.1 as isize + translate.1,
    );

    (
        center_id.to_string(),
        format!("{},{}", id_2026_coordinates.0, id_2026_coordinates.1).to_string(),
    )
}
