// https://adventofcode.com/2026/day/3

pub fn solution_part1(input: &str) -> usize {
    let map = Map::from_input(input);
    let mut squares_count = 0;

    for (row_i, row) in map.rows.iter().enumerate() {
        if row.len() < 2 {
            continue;
        }

        for (i, col_i) in row[..row.len() - 1].iter().enumerate() {
            for next_col_i in row[i + 1..].iter() {
                if let Some(next_row) = map.rows.get(row_i + (next_col_i - col_i))
                    && next_row.contains(col_i)
                    && next_row.contains(next_col_i)
                {
                    squares_count += 1;
                }
            }
        }
    }

    squares_count
}

pub fn solution_part2(input: &str) -> usize {
    let map = Map::from_input(input);
    let mut squares_count = 0;

    for (top_row_i, top_row) in map.rows.iter().enumerate() {
        for left_col_i in top_row {
            let left_col_i = *left_col_i;
            // search for the "right col" in any row equal or after this
            // because squares can be rotated at any rotation
            for (right_col_row_i, right_col_row) in map.rows.iter().enumerate().skip(top_row_i) {
                for right_col_i in right_col_row {
                    let right_col_i = *right_col_i;

                    if left_col_i >= right_col_i {
                        continue;
                    }

                    // the square would be outside the map
                    if left_col_i < right_col_row_i - top_row_i {
                        continue;
                    }

                    let left_col_bottom_row_i = top_row_i + (right_col_i - left_col_i);
                    let left_col_bottom_match_col_i = left_col_i - (right_col_row_i - top_row_i);

                    let right_col_bottom_row_i = right_col_row_i + (right_col_i - left_col_i);
                    let right_col_bottom_match_col_i = right_col_i - (right_col_row_i - top_row_i);

                    if let Some(left_col_bottom_row) = map.rows.get(left_col_bottom_row_i)
                        && left_col_bottom_row.contains(&left_col_bottom_match_col_i)
                    {
                        if let Some(right_col_bottom_row) = map.rows.get(right_col_bottom_row_i)
                            && right_col_bottom_row.contains(&right_col_bottom_match_col_i)
                        {
                            squares_count += 1;
                        }
                    }
                }
            }
        }
    }

    squares_count
}

struct Map {
    rows: Vec<Vec<usize>>, // each usize is the column index of a tree in the row
}

impl Map {
    fn from_input(input: &str) -> Self {
        Self {
            rows: input
                .trim()
                .lines()
                .map(|l| {
                    l.bytes()
                        .enumerate()
                        .filter_map(|(i, b)| if b == b'#' { Some(i) } else { None })
                        .collect()
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = ".#..#
.....
.....
.#..#
.....";
    const EXAMPLE2: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const EXAMPLE3: &str = "#####
#####
#####
#####
#####";
    const EXAMPLE4: &str = ".#...
....#
.....
#....
...#.";
    const EXAMPLE5: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    const EXAMPLE6: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const EXAMPLE7: &str = "#######
#######
#######
#######
#######
#######
#######";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example1() {
        assert_eq!(solution_part1(EXAMPLE1), 1);
    }

    #[test]
    fn test_part1_example2() {
        assert_eq!(solution_part1(EXAMPLE2), 5);
    }

    #[test]
    fn test_part1_example3() {
        assert_eq!(solution_part1(EXAMPLE3), 30);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 343);
    }

    #[test]
    fn test_part2_example1() {
        assert_eq!(solution_part2(EXAMPLE1), 1);
    }

    #[test]
    fn test_part2_example2() {
        assert_eq!(solution_part2(EXAMPLE2), 6);
    }

    #[test]
    fn test_part2_example4() {
        assert_eq!(solution_part2(EXAMPLE4), 1);
    }

    #[test]
    fn test_part2_example5() {
        assert_eq!(solution_part2(EXAMPLE5), 6);
    }

    #[test]
    fn test_part2_example6() {
        assert_eq!(solution_part2(EXAMPLE6), 5);
    }

    #[test]
    fn test_part2_example7() {
        assert_eq!(solution_part2(EXAMPLE7), 196);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 1413);
    }
}
