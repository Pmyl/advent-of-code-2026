// https://adventofcode.com/2026/day/11

use std::{
    io::{Write, stdout},
    time::Instant,
};

pub fn solution_part1(input: &str) -> usize {
    const START: isize = 2026;
    execute(START, parse(input)) as usize
}

pub fn solution_part2(input: &str) -> usize {
    const END: isize = 2026;
    count_execute_reverse(END, parse(input)) as usize
}

fn count_execute_reverse(end: isize, expressions: Vec<Expression>) -> usize {
    let full_length = expressions.len();
    let expressions = optimize_for_reverse(expressions);
    println!(
        "OPTIMISED EXPRS FROM {} TO {}",
        full_length,
        expressions.len()
    );

    let mut cases = vec![end];
    let mut new_cases = vec![];

    let run_assignment_reverse = |acc, assignment: &Assignment| {
        let Assignment(negate, n) = assignment;
        (acc - n) * *negate as isize // acc = prev + n => prev = acc - n
    };

    for (i, expression) in expressions.into_iter().enumerate() {
        print!(
            "i:{i} n:{} (>2^{}) [{:?}]",
            cases.len(),
            cases.len().ilog2(),
            expression
        );
        stdout().flush().unwrap();
        let start = Instant::now();

        for acc in cases.drain(..) {
            match &expression {
                Expression::IfGreater(n, assignment) => {
                    let new_acc = run_assignment_reverse(acc, assignment);

                    if new_acc > *n {
                        new_cases.push(new_acc);
                    }

                    if acc <= *n {
                        new_cases.push(acc);
                    }
                }
                Expression::IfLess(n, assignment) => {
                    let new_acc = run_assignment_reverse(acc, assignment);

                    if new_acc < *n {
                        new_cases.push(new_acc);
                    }

                    if acc >= *n {
                        new_cases.push(acc);
                    }
                }
                Expression::DoIt(assignment) => {
                    new_cases.push(run_assignment_reverse(acc, assignment))
                }
            }
        }

        println!(" | {}ms", start.elapsed().as_millis());
        std::mem::swap(&mut cases, &mut new_cases);
    }

    cases.len()
}

fn optimize_for_reverse(expressions: Vec<Expression>) -> Vec<Expression> {
    let mut new_expressions = vec![expressions[expressions.len() - 1].clone()];

    for expression in expressions.into_iter().rev().skip(1) {
        match (new_expressions.last_mut(), &expression) {
            (
                Some(Expression::DoIt(Assignment(next_negate, next_acc))),
                Expression::DoIt(Assignment(current_negate, current_acc)),
            ) => {
                *next_acc = *next_acc + (current_acc * (*next_negate as isize));
                *next_negate = *next_negate * current_negate;
            }
            _ => new_expressions.push(expression),
        };
    }

    new_expressions
}

fn execute(mut acc: isize, expressions: Vec<Expression>) -> isize {
    let run_assignment = |acc, assignment: Assignment| {
        let Assignment(negate, n) = assignment;
        n + acc * negate as isize
    };

    for expression in expressions {
        match expression {
            Expression::IfGreater(n, op) if acc > n => acc = run_assignment(acc, op),
            Expression::IfLess(n, op) if acc < n => acc = run_assignment(acc, op),
            Expression::DoIt(op) => acc = run_assignment(acc, op),
            _ => {}
        }
    }

    acc
}

fn parse(input: &str) -> Vec<Expression> {
    input
        .trim()
        .lines()
        .map(|assignment| {
            let mut tokens = assignment.trim_start_matches("acc = ").split_whitespace();

            let assignment = if let Ok(number) = tokens.next().unwrap().parse::<isize>() {
                tokens.next(); // always "-"
                tokens.next(); // always "acc"
                Assignment(-1, number)
            } else {
                tokens.next(); // always "+"
                Assignment(1, tokens.next().unwrap().parse::<isize>().unwrap())
            };

            // always "if" or nothing
            if let Some(_) = tokens.next() {
                tokens.next(); // always "acc"
                match (tokens.next().unwrap(), tokens.next().unwrap()) {
                    ("<", compare) => {
                        Expression::IfLess(compare.parse::<isize>().unwrap(), assignment)
                    }
                    (">", compare) => {
                        Expression::IfGreater(compare.parse::<isize>().unwrap(), assignment)
                    }
                    _ => unreachable!(),
                }
            } else {
                Expression::DoIt(assignment)
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
struct Assignment(i8, isize); // acc * i8 + isize (i8 is either 1 or -1, used to negate acc)

#[derive(Clone, Debug, PartialEq)]
enum Expression {
    IfGreater(isize, Assignment), // if acc > isize then Assignment
    IfLess(isize, Assignment),    // if acc < isize then Assignment
    DoIt(Assignment),             // Assignment
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 3545);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 309390566);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), 40);
    }

    #[test]
    fn test_part2_actual() {
        assert_eq!(solution_part2(INPUT), 0);
    }

    #[test]
    fn test_optimize_for_reverse() {
        assert_eq!(
            optimize_for_reverse(vec![
                Expression::DoIt(Assignment(-1, 1538)),
                Expression::DoIt(Assignment(-1, 2109)),
            ]),
            vec![Expression::DoIt(Assignment(1, 2109 - 1538)),]
        );
        assert_eq!(
            optimize_for_reverse(vec![
                Expression::DoIt(Assignment(-1, 1538)),
                Expression::DoIt(Assignment(1, 2109)),
            ]),
            vec![Expression::DoIt(Assignment(-1, 2109 + 1538)),]
        );
        assert_eq!(
            optimize_for_reverse(vec![
                Expression::DoIt(Assignment(-1, 400)),
                Expression::DoIt(Assignment(1, 1538)),
                Expression::DoIt(Assignment(1, 2109)),
            ]),
            vec![Expression::DoIt(Assignment(-1, 400 + 2109 + 1538)),]
        );
    }
}
