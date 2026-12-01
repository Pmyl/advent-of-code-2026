// https://adventofcode.com/2026/day/1

pub fn solution_part1(input: &str) -> usize {
    let mut ids: [usize; 1000] = [0; 1000];
    input
        .trim()
        .lines()
        .filter_map(|l| l.parse::<usize>().ok())
        .for_each(|v| ids[v] = ids[v] + 1);
    let mut ids = ids
        .into_iter()
        .enumerate()
        .filter(|(_, c)| *c != 0)
        .collect::<Vec<_>>();
    ids.sort_by(|a, b| b.1.cmp(&a.1));
    ids[0].0 * ids[1].0 * ids[2].0
}

pub fn solution_part2(input: &str) -> usize {
    let mut ids: [usize; 1000] = [0; 1000];
    input
        .trim()
        .lines()
        .filter_map(|l| l.parse::<usize>().ok())
        .for_each(|v| ids[v] = ids[v] + 1);
    let mut ids = ids
        .into_iter()
        .enumerate()
        .filter(|(_, c)| *c != 0)
        .collect::<Vec<_>>();
    ids.sort_by(|a, b| a.1.cmp(&b.1));
    ids[0].0 * ids[1].0 * ids[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 129518750);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), 193050);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 284756420);
    }
}
