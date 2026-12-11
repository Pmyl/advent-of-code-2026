// https://adventofcode.com/2026/day/10

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

pub fn solution_part1(input: &str) -> usize {
    let regions = Regions::from_input(input);
    regions
        .list
        .into_iter()
        .fold(1, |acc, region| acc * region.navigate_to_safety())
}

pub fn solution_part2(input: &str) -> usize {
    let regions = Regions::from_input(input);
    regions.list.into_iter().fold(1, |acc, region| {
        acc * region.navigate_to_safety_with_broadcast()
    })
}

struct Regions {
    list: Vec<Region>,
}

struct Region {
    robots: Vec<(isize, isize)>,
    shelters: Vec<(isize, isize)>,
    path: HashSet<(isize, isize)>,
}

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

struct BroadcastPath {
    steps: usize,
    robots: Vec<(isize, isize)>,
    priority: usize,
}

impl PartialOrd for BroadcastPath {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.priority.partial_cmp(&other.priority)
    }
}

impl Ord for BroadcastPath {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl PartialEq for BroadcastPath {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority
    }
}

impl Eq for BroadcastPath {}

impl Region {
    fn navigate_to_safety(&self) -> usize {
        let shelters: HashSet<(isize, isize)> = HashSet::from_iter(self.shelters.iter().cloned());

        self.robots
            .iter()
            .map(|robot| {
                let mut paths: VecDeque<(usize, (isize, isize), Option<(isize, isize)>)> =
                    VecDeque::from_iter([(1, *robot, None)]);

                loop {
                    let (steps, robot, prev) = paths.pop_back().unwrap();

                    for direction in DIRECTIONS {
                        let new = (robot.0 + direction.0, robot.1 + direction.1);
                        if let Some(prev) = prev
                            && new == prev
                        {
                            continue;
                        }

                        if shelters.contains(&new) {
                            return steps;
                        }

                        if self.path.contains(&new) {
                            paths.push_front((steps + 1, new, Some(robot)));
                        }
                    }
                }
            })
            .sum()
    }

    fn navigate_to_safety_with_broadcast(&self) -> usize {
        let shelters: HashSet<(isize, isize)> = HashSet::from_iter(self.shelters.iter().cloned());

        let distances = self
            .shelters
            .iter()
            .fold(HashMap::new(), |mut acc, shelter| {
                acc.extend(fill_path_with_distances(*shelter, &self.path));
                acc
            });

        let mut robots_paths: BinaryHeap<Reverse<BroadcastPath>> = BinaryHeap::new();
        robots_paths.push(Reverse(BroadcastPath {
            steps: 0,
            robots: self.robots.clone(),
            priority: self.robots.iter().map(|r| distances[r]).sum(),
        }));

        let mut walked_states = HashMap::<Vec<(isize, isize)>, usize>::new();

        while let Some(Reverse(BroadcastPath { steps, robots, .. })) = robots_paths.pop() {
            if robots.iter().all(|r| shelters.contains(r)) {
                return steps;
            }
            walked_states.insert(robots.clone(), steps);

            for direction in DIRECTIONS {
                let mut robots_has_moved = false;
                let new_robots = robots
                    .iter()
                    .map(|robot| {
                        let new_robot = (robot.0 + direction.0, robot.1 + direction.1);
                        if self.path.contains(&new_robot) {
                            robots_has_moved = true;
                            new_robot
                        } else {
                            *robot
                        }
                    })
                    .collect::<Vec<_>>();

                if robots_has_moved {
                    let already_there = walked_states.contains_key(&new_robots);
                    if !already_there {
                        robots_paths.push(Reverse(BroadcastPath {
                            steps: steps + 1,
                            priority: new_robots.iter().map(|r| distances[r]).sum::<usize>()
                                / new_robots.len()
                                + steps,
                            robots: new_robots,
                        }));
                    }
                }
            }
        }

        unreachable!();
    }
}

fn fill_path_with_distances(
    shelter: (isize, isize),
    path: &HashSet<(isize, isize)>,
) -> HashMap<(isize, isize), usize> {
    let mut paths: VecDeque<(usize, (isize, isize))> = VecDeque::from_iter([(0, shelter)]);
    let mut distance_path = HashMap::new();

    while let Some((steps, shelter)) = paths.pop_back() {
        distance_path.insert(shelter, steps);

        for direction in DIRECTIONS {
            let new = (shelter.0 + direction.0, shelter.1 + direction.1);
            if distance_path.contains_key(&new) {
                continue;
            }

            if path.contains(&new) {
                paths.push_front((steps + 1, new));
            }
        }
    }

    distance_path
}

#[allow(dead_code)]
fn print_map(
    path: &HashSet<(isize, isize)>,
    shelters: &Vec<(isize, isize)>,
    robots: &Vec<(isize, isize)>,
    distances: Option<&HashMap<(isize, isize), usize>>,
) {
    let max_x = path.iter().max_by_key(|(x, _)| x).unwrap().0;
    let max_y = path.iter().max_by_key(|(_, y)| y).unwrap().1;
    let min_x = path.iter().min_by_key(|(x, _)| x).unwrap().0;
    let min_y = path.iter().min_by_key(|(_, y)| y).unwrap().1;

    (0..=max_x + 1).for_each(|_| print!("#"));
    println!();
    for y in min_y..=max_y {
        print!("#");
        for x in min_x..=max_x {
            let is_path = path.contains(&(x, y));
            let is_shelter = shelters.contains(&(x, y));
            let is_robot = robots.contains(&(x, y));
            if is_robot && is_shelter {
                print!("*");
            } else if is_robot {
                print!("@");
            } else if is_shelter {
                print!("S");
            } else if is_path {
                if let Some(distances) = distances
                    && distances.contains_key(&(x, y))
                {
                    let distance = distances[&(x, y)];
                    if distance > 30 {
                        print!(".");
                    } else if distance > 9 {
                        print!("{}", char::from(distance as u8 + 55));
                    } else {
                        print!("{}", distance);
                    }
                } else {
                    print!(".");
                }
            } else {
                print!("#");
            }
        }
        print!("#");
        println!();
    }
    (0..=max_x + 1).for_each(|_| print!("#"));
    println!();
    println!();
}

impl Regions {
    fn from_input(input: &str) -> Self {
        Self {
            list: input
                .trim()
                .split("\n\n")
                .map(|r| {
                    let mut robots = vec![];
                    let mut shelters = vec![];
                    let mut path = HashSet::new();

                    for (y, line) in r.lines().enumerate() {
                        for (x, c) in line.bytes().enumerate() {
                            match c {
                                b'#' => {}
                                b'@' => {
                                    robots.push((x as isize, y as isize));
                                    path.insert((x as isize, y as isize));
                                }
                                b'S' => {
                                    shelters.push((x as isize, y as isize));
                                    path.insert((x as isize, y as isize));
                                }
                                b'.' => {
                                    path.insert((x as isize, y as isize));
                                }
                                _ => unreachable!(),
                            }
                        }
                    }

                    Region {
                        robots,
                        shelters,
                        path,
                    }
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 48384);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 30468096000);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), 21 * 16 * 34);
    }

    #[test]
    fn test_part2_actual() {
        assert_eq!(solution_part2(INPUT), 591847776);
    }

    #[test]
    fn test_fill_distances() {
        let region = &Regions::from_input(
            "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################",
        )
        .list[0];

        let path = fill_path_with_distances(region.shelters[0], &region.path);

        assert_eq!(path.len(), 17);

        assert_eq!(path[&(1, 1)], 8);
        assert_eq!(path[&(1, 2)], 7);
        assert_eq!(path[&(1, 3)], 6);
        assert_eq!(path[&(2, 3)], 5);
        assert_eq!(path[&(3, 3)], 4);
        assert_eq!(path[&(4, 3)], 3);
        assert_eq!(path[&(5, 3)], 2);
        assert_eq!(path[&(5, 4)], 1);
        assert_eq!(path[&(5, 5)], 0);

        assert_eq!(path[&(4, 5)], 1);
        assert_eq!(path[&(2, 1)], 9);
    }
}
