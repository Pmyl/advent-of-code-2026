// https://adventofcode.com/2026/day/2

// pattern: roygbv
// indices: 012345

const DISTANCES: [[usize; 6]; 6] = [
    //r o  y  g  b  v <- end
    [6, 1, 2, 3, 4, 5], // r <- start
    [5, 6, 1, 2, 3, 4], // o
    [4, 5, 6, 1, 2, 3], // y
    [3, 4, 5, 6, 1, 2], // g
    [2, 3, 4, 5, 6, 1], // b
    [1, 2, 3, 4, 5, 6], // v
];

// from index to order priority to achieve the longest path.
// since it starts always from 'r' (index 0), the longest is 'r' itself
//  and from there it's from the end backwards v b g y o
const FROM_INDEX_TO_ORDERING: [usize; 6] = [0, 5, 4, 3, 2, 1];

// it's the same as the other one lol, but written for clarity
// otherwise I won't remember next time I read it
const FROM_ORDERING_TO_INDEX: [usize; 6] = [0, 5, 4, 3, 2, 1];

// from char* to DISTANCES index
// *: char - 'a' so that 'a' is 0 and the rest is incremental
const TO_INDEX: [usize; 26] = [
    usize::MAX, // a
    4,          // b
    usize::MAX, // c
    usize::MAX, // d
    usize::MAX, // e
    usize::MAX, // f
    3,          // g
    usize::MAX, // h
    usize::MAX, // i
    usize::MAX, // j
    usize::MAX, // k
    usize::MAX, // l
    usize::MAX, // m
    usize::MAX, // n
    1,          // o
    usize::MAX, // p
    usize::MAX, // q
    0,          // r
    usize::MAX, // s
    usize::MAX, // t
    usize::MAX, // u
    5,          // v
    usize::MAX, // w
    usize::MAX, // x
    2,          // y
    usize::MAX, // z
];

pub fn solution_part1(input: &str) -> usize {
    input
        .trim()
        .bytes()
        .map(|c| c - b'a')
        .map(|c| TO_INDEX[c as usize])
        .fold((0, 0), |(current, sum), waypoint| {
            (waypoint, sum + DISTANCES[current][waypoint])
        })
        .1
}

pub fn solution_part2(input: &str) -> usize {
    let mut ordering_ids = input
        .trim()
        .bytes()
        .map(|c| c - b'a')
        .map(|c| TO_INDEX[c as usize])
        .map(|i| FROM_INDEX_TO_ORDERING[i])
        .collect::<Vec<_>>();
    ordering_ids.sort();
    ordering_ids
        .into_iter()
        .map(|o| FROM_ORDERING_TO_INDEX[o])
        .fold((0, 0), |(current, sum), waypoint| {
            (waypoint, sum + DISTANCES[current][waypoint])
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";
    const EXAMPLE4: &str = "rybryb";
    const EXAMPLE5: &str = "vrvbvg";
    const EXAMPLE6: &str = "groovyyoyo";
    const EXAMPLE7: &str = "roygbvroygbvroygbv";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example1() {
        assert_eq!(solution_part1(EXAMPLE1), 11);
    }

    #[test]
    fn test_part1_example2() {
        assert_eq!(solution_part1(EXAMPLE2), 30);
    }

    #[test]
    fn test_part1_example3() {
        assert_eq!(solution_part1(EXAMPLE3), 35);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 3604);
    }

    #[test]
    fn test_part2_example4() {
        assert_eq!(solution_part2(EXAMPLE4), 32);
    }

    #[test]
    fn test_part2_example5() {
        assert_eq!(solution_part2(EXAMPLE5), 33);
    }

    #[test]
    fn test_part2_example6() {
        assert_eq!(solution_part2(EXAMPLE6), 55);
    }

    #[test]
    fn test_part2_example7() {
        assert_eq!(solution_part2(EXAMPLE7), 103);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 5965);
    }
}
