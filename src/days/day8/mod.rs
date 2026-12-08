// https://adventofcode.com/2026/day/8

pub fn solution_part1(input: &str) -> String {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, password_start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, password_length) = lines.next().unwrap().split_once(": ").unwrap();
    let password_start = password_start.parse::<usize>().unwrap();
    let password_length = password_length.parse::<usize>().unwrap();

    let seed = seed.to_string();
    find_password(seed, password_start, password_length)
}

pub fn solution_part2(input: &str) -> String {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, password_start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, password_length) = lines.next().unwrap().split_once(": ").unwrap();
    let password_start = password_start.parse::<usize>().unwrap();
    let password_length = password_length.parse::<usize>().unwrap();

    let seed = seed.to_string();
    find_password(seed, password_start + 100_000_000_000_000, password_length)
}

fn find_password(seed: String, password_start: usize, password_length: usize) -> String {
    let mut password = String::new();
    let password_start_i = password_start - 1;
    let seed_len = seed.len();
    let seed = seed.chars().collect::<Vec<char>>();

    for i in password_start_i..password_start_i + password_length {
        let mut current_i = i;
        loop {
            let IterationFound {
                iteration,
                group_end_index,
            } = find_iteration(seed_len, current_i);

            if iteration != 0 {
                let original_range_start = (iteration - 1) * 2 - (iteration - 1);
                current_i = (original_range_start as isize
                    + (group_end_index as isize - current_i as isize))
                    as usize
            } else {
                password.push(seed[current_i]);
                break;
            }
        }
    }

    password
}

#[derive(Debug, PartialEq)]
struct IterationFound {
    iteration: usize,
    group_end_index: usize,
}

fn find_iteration(mut seed_length: usize, index: usize) -> IterationFound {
    let mut count = 1usize;

    loop {
        if index < seed_length {
            if count == 1 {
                return IterationFound {
                    iteration: 0,
                    group_end_index: seed_length - 1,
                };
            }

            return IterationFound {
                iteration: count - 1,
                group_end_index: seed_length - 1,
            };
        }

        seed_length += count;
        count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), "dctjhkfcdrjhdctj");
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), "kfcthjrdkfcchkfc");
    }

    #[test]
    fn test_find_iterations() {
        for start_i in 0..=4 {
            assert_eq!(
                find_iteration(5, start_i),
                IterationFound {
                    iteration: 0,
                    group_end_index: 4
                }
            );
        }
        assert_eq!(
            find_iteration(5, 5),
            IterationFound {
                iteration: 1,
                group_end_index: 5
            }
        );
        for start_i in 6..=7 {
            assert_eq!(
                find_iteration(5, start_i),
                IterationFound {
                    iteration: 2,
                    group_end_index: 7
                }
            );
        }
        for start_i in 8..=10 {
            assert_eq!(
                find_iteration(5, start_i),
                IterationFound {
                    iteration: 3,
                    group_end_index: 10
                }
            );
        }
        for start_i in 11..=14 {
            assert_eq!(
                find_iteration(5, start_i),
                IterationFound {
                    iteration: 4,
                    group_end_index: 14
                }
            );
        }
    }
}
