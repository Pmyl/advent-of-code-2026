// https://adventofcode.com/2026/day/6

use std::{
    collections::{HashMap, HashSet},
    str::Bytes,
};

pub fn solution_part1(input: &str) -> usize {
    let system = LightningSystem::from_input(input);
    let length = system.find_length();
    let target = length / 2 + 1; // how many steps diagonally to get to the middle

    // start from corner and move diagonally
    let mut diagonal = *system
        .map
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .map(|(id, _)| id)
        .unwrap();

    let mut connections = system.map[&diagonal].iter();
    let mut id1 = *connections.next().unwrap();
    let mut id2 = *connections.next().unwrap();

    for _ in 0..target - 1 {
        diagonal = *system.map[&id1]
            .iter()
            .find(|connection| **connection != diagonal && system.map[&id2].contains(connection))
            .unwrap();
        let mut connections = system.map[&diagonal].iter();
        (id1, id2) = {
            (
                *connections.find(|c| **c != id1 && **c != id2).unwrap(),
                *connections.find(|c| **c != id1 && **c != id2).unwrap(),
            )
        };
    }

    diagonal
}

pub fn solution_part2(
    input: &str,
    real_coordinate_1: (usize, usize),
    real_coordinate_2: (usize, usize),
    real_coordinate_3: (usize, usize),
    find_light: usize,
) -> (usize, usize) {
    let system = LightningSystem::from_input(input);
    let matrix = make_matrix(&system);
    let find_coordinates = |l: usize| {
        for (x, col) in matrix.iter().enumerate() {
            for y in 0..col.len() {
                if col[y] == l {
                    return (x, y);
                }
            }
        }
        unreachable!();
    };
    let length = matrix.len();
    let center = length / 2;
    let coordinate_1 = find_coordinates(1);
    let coordinate_2 = find_coordinates(2);
    let coordinate_3 = find_coordinates(3);

    let (current_coordinate_1, flips, rotations) = find_frame_or_reference(
        real_coordinate_1,
        real_coordinate_2,
        real_coordinate_3,
        coordinate_1,
        coordinate_2,
        coordinate_3,
        center,
    );

    let coordinate_to_find = find_coordinates(find_light);
    let reoriented = reorient(coordinate_to_find, center, rotations, flips);
    let translation = (
        real_coordinate_1.0 as isize - current_coordinate_1.0 as isize,
        real_coordinate_1.1 as isize - current_coordinate_1.1 as isize,
    );
    (
        (reoriented.0 as isize + translation.0) as usize,
        (reoriented.1 as isize + translation.1) as usize,
    )
}

fn reorient(
    (mut x, mut y): (usize, usize),
    center: usize,
    rotations: usize,
    flips: usize,
) -> (usize, usize) {
    (x, y) = flip(flips, center, (x, y));
    (x, y) = rotate(rotations, center, (x, y));
    (x, y)
}

fn find_frame_or_reference(
    real_coordinate_1: (usize, usize),
    real_coordinate_2: (usize, usize),
    real_coordinate_3: (usize, usize),
    coordinate_1: (usize, usize),
    coordinate_2: (usize, usize),
    coordinate_3: (usize, usize),
    center: usize,
) -> ((usize, usize), usize, usize) {
    let mut rotations = 0;
    // 0: no flips, 1: horizontal, 2: vertical, 3: horizontal + vertical
    let mut flips = 0;

    let mut current_coordinate_1;
    let mut current_coordinate_2;
    let mut current_coordinate_3;

    loop {
        current_coordinate_1 = reorient(coordinate_1, center, rotations, flips);
        current_coordinate_2 = reorient(coordinate_2, center, rotations, flips);
        current_coordinate_3 = reorient(coordinate_3, center, rotations, flips);

        if (
            current_coordinate_1.0 as isize - current_coordinate_2.0 as isize,
            current_coordinate_1.1 as isize - current_coordinate_2.1 as isize,
        ) == (
            real_coordinate_1.0 as isize - real_coordinate_2.0 as isize,
            real_coordinate_1.1 as isize - real_coordinate_2.1 as isize,
        ) && (
            current_coordinate_1.0 as isize - current_coordinate_3.0 as isize,
            current_coordinate_1.1 as isize - current_coordinate_3.1 as isize,
        ) == (
            real_coordinate_1.0 as isize - real_coordinate_3.0 as isize,
            real_coordinate_1.1 as isize - real_coordinate_3.1 as isize,
        ) && (
            current_coordinate_3.0 as isize - current_coordinate_2.0 as isize,
            current_coordinate_3.1 as isize - current_coordinate_2.1 as isize,
        ) == (
            real_coordinate_3.0 as isize - real_coordinate_2.0 as isize,
            real_coordinate_3.1 as isize - real_coordinate_2.1 as isize,
        ) {
            break;
        }

        // 3 rotations of 90 degs + first time is enough to cover 360 degs
        if rotations == 3 {
            if flips == 3 {
                unreachable!("can't find correct frame of reference");
            }

            flips += 1;
            rotations = 0;
        } else {
            rotations += 1;
        }
    }

    (current_coordinate_1, flips, rotations)
}

// 0: no flips, 1: horizontal, 2: vertical, 3: horizontal + vertical
fn flip(flips: usize, center: usize, (mut x, mut y): (usize, usize)) -> (usize, usize) {
    match flips {
        0 => {}
        1 => {
            x = (x as isize + (center as isize - x as isize) * 2) as usize;
        }
        2 => {
            y = (y as isize + (center as isize - y as isize) * 2) as usize;
        }
        3 => {
            x = (x as isize + (center as isize - x as isize) * 2) as usize;
            y = (y as isize + (center as isize - y as isize) * 2) as usize;
        }
        _ => unreachable!(),
    }

    (x, y)
}

// counter clockwise 90 degs rotations
fn rotate(rotations: usize, center: usize, (mut x, mut y): (usize, usize)) -> (usize, usize) {
    for _ in 0..rotations {
        (x, y) = (
            (center as isize - (center as isize - y as isize)) as usize,
            (center as isize + (center as isize - x as isize)) as usize,
        );
    }

    (x, y)
}

fn make_matrix(system: &LightningSystem) -> Vec<Vec<usize>> {
    let length = system.find_length();
    let mut matrix = vec![vec![0; length]; length];

    let mut x = 0;
    let mut y = 0;

    matrix[x][y] = *system
        .map
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .map(|(id, _)| id)
        .unwrap();

    let mut connections = system.map[&matrix[x][y]].iter();
    // right (any frame of reference here, it could be flipped and/or rotated)
    matrix[x][y + 1] = *connections.next().unwrap();
    // down
    matrix[x + 1][y] = *connections.next().unwrap();

    loop {
        loop {
            // find right-down from right and down and current
            matrix[x + 1][y + 1] = *system.map[&matrix[x][y + 1]]
                .iter()
                .find(|connection| {
                    **connection != matrix[x][y]
                        && system.map[&matrix[x + 1][y]].contains(connection)
                })
                .unwrap();

            x += 1;

            if x == length - 1 {
                break;
            }

            // find right from left and down and up and current
            matrix[x + 1][y] = *system.map[&matrix[x][y]]
                .iter()
                .find(|l| {
                    **l != matrix[x - 1][y]
                        && **l != matrix[x][y + 1]
                        && (y == 0 || matrix[x][y - 1] != **l)
                })
                .unwrap();
        }

        x = 0;
        y += 1;

        if y == length - 1 {
            break;
        }

        // find down from up and right and current
        matrix[x][y + 1] = *system.map[&matrix[x][y]]
            .iter()
            .find(|connection| **connection != matrix[x][y - 1] && **connection != matrix[x + 1][y])
            .unwrap();
    }

    matrix
}

struct LightningSystem {
    map: HashMap<usize, HashSet<usize>>,
}

impl LightningSystem {
    fn from_input(input: &str) -> Self {
        let mut map = HashMap::<usize, HashSet<usize>>::new();

        for line in input.trim().lines() {
            let mut bytes = line.bytes();
            let id = Self::parse_id(&mut bytes);
            let connected_ids = Self::parse_ids(&mut bytes);
            for connected_id in &connected_ids {
                map.entry(*connected_id)
                    .or_insert_with(|| HashSet::new())
                    .insert(id);
            }
            map.entry(id)
                .or_insert_with(|| HashSet::new())
                .extend(connected_ids);
        }

        LightningSystem { map }
    }

    fn parse_id(bytes: &mut Bytes) -> usize {
        let mut id = 0usize;

        loop {
            match bytes.next() {
                None => break,
                Some(v) if v == b'-' => break,
                Some(n) => id = id * 10 + (n - b'0') as usize,
            }
        }

        id
    }

    fn parse_ids(bytes: &mut Bytes) -> HashSet<usize> {
        let mut ids = HashSet::new();

        loop {
            let mut id = 0;
            loop {
                match bytes.next() {
                    None => {
                        ids.insert(id);
                        return ids;
                    }
                    Some(v) if v == b'-' || v == b',' => break,
                    Some(n) => id = id * 10 + (n - b'0') as usize,
                }
            }
            ids.insert(id);
        }
    }

    fn find_length(&self) -> usize {
        self.map
            .iter()
            .filter(|(_, connections)| connections.len() == 3)
            .count()
            / 4
            + 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 1313);
    }

    #[test]
    fn no_test_part2_example() {
        assert_eq!(
            solution_part2(EXAMPLE, (11, 20), (10, 22), (12, 20), 7),
            (12, 22)
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            solution_part2(INPUT, (47, 30), (29, 59), (56, 35), 2026),
            (46, 56)
        );
    }

    #[test]
    fn test_parse_id() {
        assert_eq!(LightningSystem::parse_id(&mut "5-1,4".bytes()), 5);
        assert_eq!(
            LightningSystem::parse_ids(&mut "1,4".bytes()),
            HashSet::from([1, 4])
        );
        assert_eq!(
            LightningSystem::from_input("5-1,4").map,
            HashMap::from([
                (5, HashSet::from([1, 4])),
                (1, HashSet::from([5])),
                (4, HashSet::from([5]))
            ])
        );
    }

    #[test]
    fn test_flips() {
        assert_eq!(flip(1, 1, (0, 1)), (2, 1));
        assert_eq!(flip(1, 1, (1, 1)), (1, 1));
        assert_eq!(flip(1, 2, (0, 1)), (4, 1));
        assert_eq!(flip(1, 2, (1, 1)), (3, 1));
        assert_eq!(flip(1, 2, (2, 1)), (2, 1));
        assert_eq!(flip(2, 2, (2, 1)), (2, 3));
        assert_eq!(flip(3, 2, (0, 1)), (4, 3));
    }

    #[test]
    fn test_rotate() {
        assert_eq!(rotate(0, 2, (0, 1)), (0, 1));
        assert_eq!(rotate(1, 2, (0, 1)), (1, 4));
        assert_eq!(rotate(1, 2, (1, 4)), (4, 3));
        assert_eq!(rotate(1, 2, (4, 3)), (3, 0));
        assert_eq!(rotate(1, 2, (3, 0)), (0, 1));
    }
}
