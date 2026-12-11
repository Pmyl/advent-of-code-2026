// https://adventofcode.com/2026/day/9

use std::collections::HashSet;

pub fn solution_part1(input: &str) -> usize {
    let mut circuit = Circuit::from_input(input);
    deduce_traces(&mut circuit);
    calculate_time(&circuit)
}

pub fn solution_part2(input: &str) -> usize {
    let mut circuit = Circuit::from_input(input);
    deduce_traces(&mut circuit);
    complete_traces(&mut circuit);
    print_circuit(&circuit);
    calculate_time(&circuit)
}

fn deduce_traces(circuit: &mut Circuit) -> Option<HashSet<(usize, usize)>> {
    let mut deducted_traces = HashSet::<(usize, usize)>::new();

    let max_y = circuit.height - 1;
    let max_x = circuit.width - 1;

    if circuit.set_if_empty(0, 0, b'F') {
        deducted_traces.insert((0, 0));
    }
    if circuit.set_if_empty(max_x, 0, b'7') {
        deducted_traces.insert((max_x, 0));
    }
    if circuit.set_if_empty(max_x, max_y, b'J') {
        deducted_traces.insert((max_x, max_y));
    }
    if circuit.set_if_empty(0, max_y, b'L') {
        deducted_traces.insert((0, max_y));
    }

    loop {
        circuit.modified = false;

        for y in 0..circuit.height {
            for x in 0..circuit.width {
                if circuit.get(x, y) != b'.' {
                    continue;
                }

                let have_to_connect_up =
                    y != 0 && [b'|', b'F', b'7'].contains(&circuit.get(x, y - 1));
                let can_connect_up =
                    have_to_connect_up || y != 0 && [b'.'].contains(&circuit.get(x, y - 1));

                let have_to_connect_down =
                    y != max_y && [b'|', b'J', b'L'].contains(&circuit.get(x, y + 1));
                let can_connect_down =
                    have_to_connect_down || y != max_y && [b'.'].contains(&circuit.get(x, y + 1));

                let have_to_connect_left =
                    x != 0 && [b'-', b'L', b'F'].contains(&circuit.get(x - 1, y));
                let can_connect_left =
                    have_to_connect_left || x != 0 && [b'.'].contains(&circuit.get(x - 1, y));

                let have_to_connect_right =
                    x != max_x && [b'-', b'7', b'J'].contains(&circuit.get(x + 1, y));
                let can_connect_right =
                    have_to_connect_right || x != max_x && [b'.'].contains(&circuit.get(x + 1, y));

                let mut deducted = true;
                // TODO: probably the top half of this "have_to" match can be removed
                //       to try after finding a working solution
                match (
                    have_to_connect_up,
                    have_to_connect_right,
                    have_to_connect_down,
                    have_to_connect_left,
                ) {
                    (true, true, false, false) => circuit.set(x, y, b'L'),
                    (true, false, true, false) => circuit.set(x, y, b'|'),
                    (true, false, false, true) => circuit.set(x, y, b'J'),
                    (false, true, true, false) => circuit.set(x, y, b'F'),
                    (false, true, false, true) => circuit.set(x, y, b'-'),
                    (false, false, true, true) => circuit.set(x, y, b'7'),
                    (true, true, true, false)
                    | (true, true, false, true)
                    | (true, false, true, true)
                    | (false, true, true, true)
                    | (true, true, true, true) => {
                        for (to_blank_x, to_blank_y) in deducted_traces {
                            circuit.set(to_blank_x, to_blank_y, b'.');
                        }
                        return None;
                    }
                    _ => {
                        match (
                            can_connect_up,
                            can_connect_right,
                            can_connect_down,
                            can_connect_left,
                        ) {
                            (true, true, false, false) => circuit.set(x, y, b'L'),
                            (true, false, true, false) => circuit.set(x, y, b'|'),
                            (true, false, false, true) => circuit.set(x, y, b'J'),
                            (false, true, true, false) => circuit.set(x, y, b'F'),
                            (false, true, false, true) => circuit.set(x, y, b'-'),
                            (false, false, true, true) => circuit.set(x, y, b'7'),
                            _ => deducted = false,
                        }
                    }
                }

                if deducted {
                    deducted_traces.insert((x, y));
                }
            }
        }

        if !circuit.modified {
            break;
        }
    }

    Some(deducted_traces)
}

fn complete_traces(circuit: &mut Circuit) {
    for y in 0..circuit.height {
        for x in 0..circuit.width {
            let next = match circuit.get(x, y) {
                b'L' => (x + 1, y),
                b'J' => (x - 1, y),
                b'F' => (x + 1, y),
                b'7' => (x - 1, y),
                _ => continue,
            };

            let current = next;
            let start = (x, y);
            let prev = start;

            // println!("START X {} START Y {}", x, y);

            if !solve_all(start, prev, current, circuit) {
                print_circuit(circuit);
                unreachable!("No solution found");
            }

            return;
        }
    }
}

fn solve_all(
    (start_x, start_y): (usize, usize),
    (mut prev_x, mut prev_y): (usize, usize),
    (mut x, mut y): (usize, usize),
    circuit: &mut Circuit,
) -> bool {
    let max_y = circuit.height - 1;
    let max_x = circuit.width - 1;

    // println!("Checking ({x}, {y})");

    // Move through existing traces without changing anything
    while circuit.get(x, y) != b'.' {
        let (new_x, new_y) = {
            let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
            match (circuit.get(x, y), step) {
                (b'7', (1, 0)) => (x, y + 1),
                (b'7', (0, -1)) => (x - 1, y),
                (b'F', (-1, 0)) => (x, y + 1),
                (b'F', (0, -1)) => (x + 1, y),
                (b'J', (1, 0)) => (x, y - 1),
                (b'J', (0, 1)) => (x - 1, y),
                (b'L', (-1, 0)) => (x, y - 1),
                (b'L', (0, 1)) => (x + 1, y),
                (b'|', (0, -1)) => (x, y - 1),
                (b'|', (0, 1)) => (x, y + 1),
                (b'-', (-1, 0)) => (x - 1, y),
                (b'-', (1, 0)) => (x + 1, y),
                _ => {
                    println!("STEP X {} STEP Y {}", step.0, step.1);
                    println!("X {} Y {}", x, y);
                    println!("PREV_X {} PREV_Y {}", prev_x, prev_y);
                    println!("TRACE {}", char::from(circuit.get(x, y)));
                    print_circuit(circuit);
                    unreachable!()
                }
            }
        };
        (prev_x, prev_y) = (x, y);
        (x, y) = (new_x, new_y);

        // println!("Checking ({x}, {y})");

        if start_x == x && start_y == y {
            for y in 0..circuit.height {
                for x in 0..circuit.width {
                    if circuit.get(x, y) == b'.' {
                        return false;
                    }
                }
            }
            // println!("DONE");
            return true;
        }
    }

    // println!("CIRCUIT");
    // print_circuit(circuit);
    // println!("X {} Y {}", x, y);
    // println!("PREV_X {} PREV_Y {}", prev_x, prev_y);

    let have_to_connect_up = y != 0 && [b'|', b'F', b'7'].contains(&circuit.get(x, y - 1));
    let can_connect_up = have_to_connect_up || y != 0 && [b'.'].contains(&circuit.get(x, y - 1));

    let have_to_connect_down = y != max_y && [b'|', b'J', b'L'].contains(&circuit.get(x, y + 1));
    let can_connect_down =
        have_to_connect_down || y != max_y && [b'.'].contains(&circuit.get(x, y + 1));

    let have_to_connect_left = x != 0 && [b'-', b'L', b'F'].contains(&circuit.get(x - 1, y));
    let can_connect_left =
        have_to_connect_left || x != 0 && [b'.'].contains(&circuit.get(x - 1, y));

    let have_to_connect_right = x != max_x && [b'-', b'7', b'J'].contains(&circuit.get(x + 1, y));
    let can_connect_right =
        have_to_connect_right || x != max_x && [b'.'].contains(&circuit.get(x + 1, y));

    let mut possibilities = vec![];

    if can_connect_up && can_connect_right && !have_to_connect_down && !have_to_connect_left {
        possibilities.push(b'L');
    }

    if can_connect_up && can_connect_down && !have_to_connect_right && !have_to_connect_left {
        possibilities.push(b'|');
    }

    if can_connect_up && can_connect_left && !have_to_connect_right && !have_to_connect_down {
        possibilities.push(b'J');
    }

    if can_connect_right && can_connect_down && !have_to_connect_up && !have_to_connect_left {
        possibilities.push(b'F');
    }

    if can_connect_right && can_connect_left && !have_to_connect_up && !have_to_connect_down {
        possibilities.push(b'-');
    }

    if can_connect_down && can_connect_left && !have_to_connect_up && !have_to_connect_right {
        possibilities.push(b'7');
    }

    // println!(
    //     "POSSIBILITIES {:?}",
    //     possibilities
    //         .iter()
    //         .map(|b| char::from(*b))
    //         .collect::<Vec<_>>()
    // );

    if possibilities.is_empty() {
        return false;
    }

    // println!();

    for possibility in possibilities {
        circuit.set(x, y, possibility);

        // Running the deduce_traces here because maybe it's faster?
        // Spoiler: nope
        let Some(deducted_traces) = deduce_traces(circuit) else {
            continue;
        };

        let (new_x, new_y) = {
            let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
            match (circuit.get(x, y), step) {
                (b'7', (1, 0)) => (x, y + 1),
                (b'7', (0, -1)) => (x - 1, y),
                (b'F', (-1, 0)) => (x, y + 1),
                (b'F', (0, -1)) => (x + 1, y),
                (b'J', (1, 0)) => (x, y - 1),
                (b'J', (0, 1)) => (x - 1, y),
                (b'L', (-1, 0)) => (x, y - 1),
                (b'L', (0, 1)) => (x + 1, y),
                (b'|', (0, -1)) => (x, y - 1),
                (b'|', (0, 1)) => (x, y + 1),
                (b'-', (-1, 0)) => (x - 1, y),
                (b'-', (1, 0)) => (x + 1, y),
                _ => unreachable!(),
            }
        };

        if solve_all((start_x, start_y), (x, y), (new_x, new_y), circuit) {
            return true;
        }

        for (to_blank_x, to_blank_y) in deducted_traces {
            circuit.set(to_blank_x, to_blank_y, b'.');
        }
    }

    circuit.set(x, y, b'.');

    // println!("RETURN FALSE");
    false
}

// fn solve_all(
//     (start_x, start_y): (usize, usize),
//     (prev_x, prev_y): (usize, usize),
//     (x, y): (usize, usize),
//     circuit: &mut Circuit,
// ) -> bool {
//     let original_circuit = circuit.clone();
//
//     let mut stack = vec![(
//         (start_x, start_y),
//         (prev_x, prev_y),
//         (x, y),
//         circuit.get(prev_x, prev_y),
//         HashSet::new(),
//     )];
//
//     while let Some(((start_x, start_y), (prev_x, prev_y), (x, y), trace, added)) = stack.pop() {
//         println!("X {} Y {}", x, y);
//         println!("PREV_X {} PREV_Y {}", prev_x, prev_y);
//
//         println!("SET {} AT X {} Y {}", char::from(trace), prev_x, prev_y);
//         circuit.set(prev_x, prev_y, trace);
//
//         println!("CIRCUIT");
//         print_circuit(circuit);
//
//         let max_y = circuit.height - 1;
//         let max_x = circuit.width - 1;
//
//         if start_x == x && start_y == y {
//             for y in 0..circuit.height {
//                 for x in 0..circuit.width {
//                     if circuit.get(x, y) == b'.' {
//                         for (changed_x, changed_y) in added {
//                             circuit.set(changed_x, changed_y, original_circuit.get(prev_x, prev_y));
//                         }
//                         continue;
//                     }
//                 }
//             }
//             println!("DONE");
//             return true;
//         }
//
//         if circuit.get(x, y) == b'.' {
//             let have_to_connect_up = y != 0 && [b'|', b'F', b'7'].contains(&circuit.get(x, y - 1));
//             let can_connect_up =
//                 have_to_connect_up || y != 0 && [b'.'].contains(&circuit.get(x, y - 1));
//
//             let have_to_connect_down =
//                 y != max_y && [b'|', b'J', b'L'].contains(&circuit.get(x, y + 1));
//             let can_connect_down =
//                 have_to_connect_down || y != max_y && [b'.'].contains(&circuit.get(x, y + 1));
//
//             let have_to_connect_left =
//                 x != 0 && [b'-', b'L', b'F'].contains(&circuit.get(x - 1, y));
//             let can_connect_left =
//                 have_to_connect_left || x != 0 && [b'.'].contains(&circuit.get(x - 1, y));
//
//             let have_to_connect_right =
//                 x != max_x && [b'-', b'7', b'J'].contains(&circuit.get(x + 1, y));
//             let can_connect_right =
//                 have_to_connect_right || x != max_x && [b'.'].contains(&circuit.get(x + 1, y));
//
//             let mut possibilities = vec![];
//
//             if can_connect_up && can_connect_right && !have_to_connect_down && !have_to_connect_left
//             {
//                 possibilities.push(b'L');
//             }
//
//             if can_connect_up && can_connect_down && !have_to_connect_right && !have_to_connect_left
//             {
//                 possibilities.push(b'|');
//             }
//
//             if can_connect_up && can_connect_left && !have_to_connect_right && !have_to_connect_down
//             {
//                 possibilities.push(b'J');
//             }
//
//             if can_connect_right && can_connect_down && !have_to_connect_up && !have_to_connect_left
//             {
//                 possibilities.push(b'F');
//             }
//
//             if can_connect_right && can_connect_left && !have_to_connect_up && !have_to_connect_down
//             {
//                 possibilities.push(b'-');
//             }
//
//             if can_connect_down && can_connect_left && !have_to_connect_up && !have_to_connect_right
//             {
//                 possibilities.push(b'7');
//             }
//
//             println!(
//                 "POSSIBILITIES {:?}",
//                 possibilities
//                     .iter()
//                     .map(|b| char::from(*b))
//                     .collect::<Vec<_>>()
//             );
//
//             if possibilities.is_empty() {
//                 circuit.set(prev_x, prev_y, original_circuit.get(prev_x, prev_y));
//                 continue;
//             }
//
//             println!();
//
//             for possibility in possibilities {
//                 let (new_x, new_y) = {
//                     let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
//                     match (possibility, step) {
//                         (b'7', (1, 0)) => (x, y + 1),
//                         (b'7', (0, -1)) => (x - 1, y),
//                         (b'F', (-1, 0)) => (x, y + 1),
//                         (b'F', (0, -1)) => (x + 1, y),
//                         (b'J', (1, 0)) => (x, y - 1),
//                         (b'J', (0, 1)) => (x - 1, y),
//                         (b'L', (-1, 0)) => (x, y - 1),
//                         (b'L', (0, 1)) => (x + 1, y),
//                         (b'|', (0, -1)) => (x, y - 1),
//                         (b'|', (0, 1)) => (x, y + 1),
//                         (b'-', (-1, 0)) => (x - 1, y),
//                         (b'-', (1, 0)) => (x + 1, y),
//                         _ => unreachable!(),
//                     }
//                 };
//
//                 stack.push(((start_x, start_y), (x, y), (new_x, new_y), possibility));
//             }
//         } else {
//             println!("ALREADY THERE {}", char::from(circuit.get(x, y)));
//             let (new_x, new_y) = {
//                 let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
//                 match (circuit.get(x, y), step) {
//                     (b'7', (1, 0)) => (x, y + 1),
//                     (b'7', (0, -1)) => (x - 1, y),
//                     (b'F', (-1, 0)) => (x, y + 1),
//                     (b'F', (0, -1)) => (x + 1, y),
//                     (b'J', (1, 0)) => (x, y - 1),
//                     (b'J', (0, 1)) => (x - 1, y),
//                     (b'L', (-1, 0)) => (x, y - 1),
//                     (b'L', (0, 1)) => (x + 1, y),
//                     (b'|', (0, -1)) => (x, y - 1),
//                     (b'|', (0, 1)) => (x, y + 1),
//                     (b'-', (-1, 0)) => (x - 1, y),
//                     (b'-', (1, 0)) => (x + 1, y),
//                     _ => {
//                         print_circuit(circuit);
//                         unreachable!("found {} {:?}", char::from(circuit.get(x, y)), step)
//                     }
//                 }
//             };
//             stack.push((
//                 (start_x, start_y),
//                 (x, y),
//                 (new_x, new_y),
//                 circuit.get(x, y),
//             ));
//         };
//     }
//
//     false
// }

// fn solve_all(
//     (start_x, start_y): (usize, usize),
//     (prev_x, prev_y): (usize, usize),
//     (x, y): (usize, usize),
//     circuit: &mut Circuit,
// ) -> bool {
//     let max_y = circuit.height - 1;
//     let max_x = circuit.width - 1;
//
//     if start_x == x && start_y == y {
//         for y in 0..circuit.height {
//             for x in 0..circuit.width {
//                 if circuit.get(x, y) == b'.' {
//                     return false;
//                 }
//             }
//         }
//         // println!("DONE");
//         return true;
//     }
//
//     // println!("CIRCUIT");
//     // print_circuit(circuit);
//     // println!("X {} Y {}", x, y);
//     // println!("PREV_X {} PREV_Y {}", prev_x, prev_y);
//
//     if circuit.get(x, y) == b'.' {
//         let have_to_connect_up = y != 0 && [b'|', b'F', b'7'].contains(&circuit.get(x, y - 1));
//         let can_connect_up =
//             have_to_connect_up || y != 0 && [b'.'].contains(&circuit.get(x, y - 1));
//
//         let have_to_connect_down =
//             y != max_y && [b'|', b'J', b'L'].contains(&circuit.get(x, y + 1));
//         let can_connect_down =
//             have_to_connect_down || y != max_y && [b'.'].contains(&circuit.get(x, y + 1));
//
//         let have_to_connect_left = x != 0 && [b'-', b'L', b'F'].contains(&circuit.get(x - 1, y));
//         let can_connect_left =
//             have_to_connect_left || x != 0 && [b'.'].contains(&circuit.get(x - 1, y));
//
//         let have_to_connect_right =
//             x != max_x && [b'-', b'7', b'J'].contains(&circuit.get(x + 1, y));
//         let can_connect_right =
//             have_to_connect_right || x != max_x && [b'.'].contains(&circuit.get(x + 1, y));
//
//         let mut possibilities = vec![];
//
//         if can_connect_up && can_connect_right && !have_to_connect_down && !have_to_connect_left {
//             possibilities.push(b'L');
//         }
//
//         if can_connect_up && can_connect_down && !have_to_connect_right && !have_to_connect_left {
//             possibilities.push(b'|');
//         }
//
//         if can_connect_up && can_connect_left && !have_to_connect_right && !have_to_connect_down {
//             possibilities.push(b'J');
//         }
//
//         if can_connect_right && can_connect_down && !have_to_connect_up && !have_to_connect_left {
//             possibilities.push(b'F');
//         }
//
//         if can_connect_right && can_connect_left && !have_to_connect_up && !have_to_connect_down {
//             possibilities.push(b'-');
//         }
//
//         if can_connect_down && can_connect_left && !have_to_connect_up && !have_to_connect_right {
//             possibilities.push(b'7');
//         }
//
//         // println!(
//         //     "POSSIBILITIES {:?}",
//         //     possibilities
//         //         .iter()
//         //         .map(|b| char::from(*b))
//         //         .collect::<Vec<_>>()
//         // );
//
//         if possibilities.is_empty() {
//             return false;
//         }
//
//         // println!();
//
//         for possibility in possibilities {
//             circuit.set(x, y, possibility);
//
//             let (new_x, new_y) = {
//                 let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
//                 match (circuit.get(x, y), step) {
//                     (b'7', (1, 0)) => (x, y + 1),
//                     (b'7', (0, -1)) => (x - 1, y),
//                     (b'F', (-1, 0)) => (x, y + 1),
//                     (b'F', (0, -1)) => (x + 1, y),
//                     (b'J', (1, 0)) => (x, y - 1),
//                     (b'J', (0, 1)) => (x - 1, y),
//                     (b'L', (-1, 0)) => (x, y - 1),
//                     (b'L', (0, 1)) => (x + 1, y),
//                     (b'|', (0, -1)) => (x, y - 1),
//                     (b'|', (0, 1)) => (x, y + 1),
//                     (b'-', (-1, 0)) => (x - 1, y),
//                     (b'-', (1, 0)) => (x + 1, y),
//                     _ => unreachable!(),
//                 }
//             };
//
//             if solve_all((start_x, start_y), (x, y), (new_x, new_y), circuit) {
//                 return true;
//             }
//         }
//
//         circuit.set(x, y, b'.');
//     } else {
//         let (new_x, new_y) = {
//             let step = (x as isize - prev_x as isize, y as isize - prev_y as isize);
//             match (circuit.get(x, y), step) {
//                 (b'7', (1, 0)) => (x, y + 1),
//                 (b'7', (0, -1)) => (x - 1, y),
//                 (b'F', (-1, 0)) => (x, y + 1),
//                 (b'F', (0, -1)) => (x + 1, y),
//                 (b'J', (1, 0)) => (x, y - 1),
//                 (b'J', (0, 1)) => (x - 1, y),
//                 (b'L', (-1, 0)) => (x, y - 1),
//                 (b'L', (0, 1)) => (x + 1, y),
//                 (b'|', (0, -1)) => (x, y - 1),
//                 (b'|', (0, 1)) => (x, y + 1),
//                 (b'-', (-1, 0)) => (x - 1, y),
//                 (b'-', (1, 0)) => (x + 1, y),
//                 _ => unreachable!(),
//             }
//         };
//         if solve_all((start_x, start_y), (x, y), (new_x, new_y), circuit) {
//             return true;
//         }
//     };
//
//     // println!("RETURN FALSE");
//     false
// }

fn calculate_time(circuit: &Circuit) -> usize {
    let mut total = 0;
    for y in 0..circuit.height {
        for x in 0..circuit.width {
            let base = match circuit.get(x, y) {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };

            total += base * (1 + y + x * 1000);
        }
    }

    total
}

fn print_circuit(circuit: &Circuit) {
    for y in 0..circuit.height {
        for x in 0..circuit.width {
            print!("{}", char::from(circuit.get(x, y)));
        }
        println!();
    }
}

#[derive(Clone)]
struct Circuit {
    matrix: Vec<Vec<u8>>,
    height: usize,
    width: usize,
    modified: bool,
}

impl Circuit {
    fn empty(width: usize, height: usize) -> Self {
        Self {
            matrix: vec![vec![b'.'; width]; height],
            height,
            width,
            modified: false,
        }
    }

    fn from_input(input: &str) -> Self {
        let matrix = input
            .lines()
            .map(|l| l.bytes().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        Self {
            height: matrix.len(),
            width: matrix[0].len(),
            matrix,
            modified: false,
        }
    }

    fn get(&self, x: usize, y: usize) -> u8 {
        self.matrix[y][x]
    }

    fn set(&mut self, x: usize, y: usize, v: u8) {
        if self.matrix[y][x] != v {
            self.matrix[y][x] = v;
            self.modified = true;
        }
    }

    fn set_if_empty(&mut self, x: usize, y: usize, v: u8) -> bool {
        if self.matrix[y][x] == b'.' {
            self.matrix[y][x] = v;
            self.modified = true;
            true
        } else {
            false
        }
    }

    fn has_empty(&self) -> bool {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == b'.' {
                    return true;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE2: &str = "F-7
|#|
L-J";

    const EXAMPLE3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example1() {
        assert_eq!(solution_part1(EXAMPLE), 290521);
    }

    #[test]
    fn test_part1_example2() {
        assert_eq!(solution_part1(EXAMPLE2), 50104);
    }

    #[test]
    fn test_part1_example3() {
        assert_eq!(solution_part1(EXAMPLE3), 1853455);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 8019015902);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE), 662985);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 0);
    }

    #[test]
    fn test_part2_custom_example() {
        assert_eq!(solution_part2("F...\n....\n...."), 0);
    }
}
