// https://adventofcode.com/2026/day/5

use std::{collections::HashSet, iter::Peekable, str::Bytes};

pub fn solution_part1(input: &str) -> usize {
    let buttons = Button::from_input(input);
    let mut possible_numbers = HashSet::new();
    recursive_pt1(&mut possible_numbers, &buttons, 0, 0);
    possible_numbers.into_iter().sum()
}

pub fn solution_part2(input: &str) -> usize {
    let buttons = Button::from_input(input);
    let mut possible_numbers = HashSet::new();
    recursive_pt2(&mut possible_numbers, &buttons, 0);
    possible_numbers.into_iter().sum()
}

#[derive(Debug)]
enum Button {
    Add(u8),
    Multiply(u8),
    Divide(u8),
    Change(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn from_input(input: &str) -> Vec<Self> {
        let mut buttons = vec![];
        let mut bytes = input.bytes().peekable();
        loop {
            if let None = bytes.peek() {
                return buttons;
            }

            buttons.push(Self::one_from_bytes(&mut bytes));
        }
    }

    fn one_from_bytes(bytes: &mut Peekable<Bytes>) -> Self {
        bytes.next(); // open square bracket
        let first = bytes.next().unwrap();
        if first.is_ascii_digit() {
            let second = bytes.next().unwrap();
            if second == b']' {
                bytes.next(); // space
                return Button::Add(first - b'0');
            }
            bytes.next(); // >
            let third = bytes.next().unwrap();
            bytes.next(); // close square bracket
            bytes.next(); // space
            return Button::Change(first - b'0', third - b'0');
        } else if first == b'*' {
            let second = bytes.next().unwrap();
            bytes.next(); // close square bracket
            bytes.next(); // space
            return Button::Multiply(second - b'0');
        } else if first == b'/' {
            let second = bytes.next().unwrap();
            bytes.next(); // close square bracket
            bytes.next(); // space
            return Button::Divide(second - b'0');
        } else if first == b'o' {
            bytes.next(); // c
            bytes.next(); // t
            bytes.next(); // close square bracket
            bytes.next(); // space
            return Button::Octal;
        }

        bytes.next(); // k
        bytes.next(); // s
        bytes.next(); // p
        bytes.next(); // close square bracket
        bytes.next(); // space
        return Button::Backspace;
    }

    fn apply(&self, n: usize) -> usize {
        match self {
            Button::Add(v) => {
                if n == 0 {
                    *v as usize
                } else {
                    n * 10 + *v as usize
                }
            }
            Button::Multiply(v) => n * *v as usize,
            Button::Divide(v) => n / *v as usize,
            Button::Change(a, b) => change(n, *a, *b),
            Button::Octal => to_octal(n),
            Button::Backspace => n / 10,
        }
    }

    fn apply_pt2(&self, n: usize) -> usize {
        let new = self.apply(n);
        if new / 10000 > 0 { n } else { new }
    }
}

fn to_octal(n: usize) -> usize {
    let mut octal = 0;
    let mut digits = 0;

    let mut new = n;
    loop {
        let rem = new % 8;
        octal = octal + rem * 10usize.pow(digits);
        digits += 1;

        if new < 8 {
            return octal;
        }
        new = new / 8;
    }
}

fn change(n: usize, a: u8, b: u8) -> usize {
    // horrible, but pt1 and pt2 are still fast so it's fine
    n.to_string()
        .replace(&format!("{}", a), &format!("{}", b))
        .parse::<usize>()
        .unwrap()
}

fn recursive_pt1(
    possible_numbers: &mut HashSet<usize>,
    buttons: &Vec<Button>,
    n: usize,
    buttons_count: usize,
) {
    possible_numbers.insert(n);
    if buttons_count < 3 {
        buttons
            .iter()
            .for_each(|b| recursive_pt1(possible_numbers, &buttons, b.apply(n), buttons_count + 1));
    }
}

fn recursive_pt2(possible_numbers: &mut HashSet<usize>, buttons: &Vec<Button>, n: usize) {
    if !possible_numbers.insert(n) {
        return;
    }

    buttons
        .iter()
        .for_each(|b| recursive_pt2(possible_numbers, &buttons, b.apply_pt2(n)));
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 24359);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), 35332647);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 37891524);
    }

    #[test]
    fn test_octal() {
        assert_eq!(to_octal(173), 255);
    }

    #[test]
    fn test_button_reader() {
        let input = EXAMPLE;
        let mut bytes = input.bytes().peekable();
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Add(9));
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Multiply(9));
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Divide(2));
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Change(1, 9));
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Octal);
        assert_matches!(Button::one_from_bytes(&mut bytes), Button::Backspace);
    }

    #[test]
    fn test_buttons() {
        assert_eq!(Button::Add(9).apply(0), 9);
        assert_eq!(Button::Add(9).apply(2), 29);
        assert_eq!(Button::Multiply(9).apply(0), 0);
        assert_eq!(Button::Multiply(9).apply(2), 18);
        assert_eq!(Button::Divide(2).apply(0), 0);
        assert_eq!(Button::Divide(2).apply(5), 2);
        assert_eq!(Button::Change(1, 9).apply(15123), 95923);
        assert_eq!(Button::Octal.apply(173), 255);
        assert_eq!(Button::Backspace.apply(123), 12);
    }
}
