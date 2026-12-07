// https://adventofcode.com/2026/day/7

use std::collections::{HashMap, HashSet, hash_map::Entry};

pub fn solution_part1(input: &str) -> (isize, isize) {
    find_location(input, String::from("SHOVEL"))
}

pub fn solution_part2(input: &str) -> (isize, isize) {
    find_location(input, String::from("X"))
}

// 1:
// Given A is between B and C, and A is between D and C, then B === D
// The "between" pair is commutative => "between B and C" === "between C and B"
// 2:
// Given A is X,Y from B, and A is X,Y from C, then B === C
// 3:
// Given A is X,Y from B, and B is -X,-Y from C, then A === C
// 4:
// A is between B and C === A is between C and B
fn simplify(instructions: &mut Instructions, mut priority_location: Location) -> Location {
    let mut map = HashMap::<String, Location>::new();
    let mut duplicates_map = HashMap::<Location, Location>::new();

    loop {
        for (k, is) in instructions.list.iter_mut() {
            for v in is {
                match v {
                    Instruction::Between(a, b) => {
                        match map.entry(format!("?{} {}", a, b)) {
                            Entry::Occupied(duplicate) if k != duplicate.get() => {
                                duplicates_map.insert(k.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(k.clone());
                            }
                            _ => {}
                        }
                        match map.entry(format!("?{} {}", b, a)) {
                            Entry::Occupied(duplicate) if k != duplicate.get() => {
                                duplicates_map.insert(k.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(k.clone());
                            }
                            _ => {}
                        }
                        match map.entry(format!("{} {}", k, b)) {
                            Entry::Occupied(duplicate) if a != duplicate.get() => {
                                duplicates_map.insert(a.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(a.clone());
                            }
                            _ => {}
                        }
                        match map.entry(format!("{} {}", k, a)) {
                            Entry::Occupied(duplicate) if b != duplicate.get() => {
                                duplicates_map.insert(b.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(b.clone());
                            }
                            _ => {}
                        }
                    }
                    Instruction::From(a, c) => {
                        // A x,y from B && A x,y from C => B === C
                        // key [A x,y]
                        match map.entry(format!("{} {:?}", k, c)) {
                            Entry::Occupied(duplicate) if a != duplicate.get() => {
                                duplicates_map.insert(a.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(a.clone());
                            }
                            _ => {}
                        }
                        // A x,y from B && C x,y from B => A === C
                        // key [x,y B]
                        match map.entry(format!("{:?} {}", c, a)) {
                            Entry::Occupied(duplicate) if k != duplicate.get() => {
                                duplicates_map.insert(k.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(k.clone());
                            }
                            _ => {}
                        }
                        // B -x,-y from C && A x,y from B => A === C
                        // key [x,y B]
                        match map.entry(format!("{:?} {}", (-c.0, -c.1), k)) {
                            Entry::Occupied(duplicate) if a != duplicate.get() => {
                                duplicates_map.insert(a.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(a.clone());
                            }
                            _ => {}
                        }
                        // C -x,-y from A && A x,y from B => C === B
                        // key [A x,y]
                        match map.entry(format!("{} {:?}", a, (-c.0, -c.1))) {
                            Entry::Occupied(duplicate) if k != duplicate.get() => {
                                duplicates_map.insert(k.clone(), duplicate.get().clone());
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert(k.clone());
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }

        if duplicates_map.is_empty() {
            break;
        }

        for (from, into) in duplicates_map.drain() {
            println!("DUPLICATE {} -> {}", from, into);
            if from == priority_location {
                priority_location = into.clone();
            }

            if let Some(v) = instructions.list.remove(&from) {
                instructions
                    .list
                    .entry(into.clone())
                    .or_insert(vec![])
                    .extend(v);
            }

            for (_, is) in instructions.list.iter_mut() {
                for v in is {
                    match v {
                        Instruction::At(_) => {}
                        Instruction::Between(a, b) => {
                            if a == &from {
                                *a = into.clone();
                            }
                            if b == &from {
                                *b = into.clone();
                            }
                        }
                        Instruction::From(a, _) => {
                            if a == &from {
                                *a = into.clone();
                            }
                        }
                    }
                }
            }
        }

        map.clear();
    }

    instructions.list.iter_mut().for_each(|a| {
        *a.1 =
            a.1.drain(..)
                .collect::<HashSet<Instruction>>()
                .into_iter()
                .collect()
    });

    priority_location
}

fn find_location(input: &str, location_to_find: Location) -> (isize, isize) {
    let mut instructions = Instructions::from_input(input);
    let location_to_find = simplify(&mut instructions, location_to_find);
    println!("LOCATION TO FIND ({})", location_to_find);
    print_instructions(&instructions);
    print_needed_instructions(&location_to_find, &instructions);
    let mut positions = HashMap::<Location, (isize, isize)>::new();
    loop {
        println!("L: {}", instructions.list.len());
        println!("P: {}", positions.len());
        if positions.len() == 347 {
            print_instructions(&instructions);
            println!("POSITIONS");
            println!("{:?}", positions);
            return (0, 0);
        }
        instructions.list.retain(|location, is| {
            is.retain(|i| match i {
                Instruction::At(coords) => {
                    positions.insert(location.clone(), *coords);
                    false
                }
                Instruction::From(from, coords) if positions.contains_key(from) => {
                    let from_coords = positions[from];
                    positions.insert(
                        location.clone(),
                        (coords.0 + from_coords.0, coords.1 + from_coords.1),
                    );
                    false
                }
                Instruction::From(from, coords) if positions.contains_key(location) => {
                    let location_coords = positions[location];
                    positions.insert(
                        from.clone(),
                        (coords.0 + location_coords.0, coords.1 + location_coords.1),
                    );
                    false
                }
                Instruction::Between(from, to)
                    if positions.contains_key(from) && positions.contains_key(to) =>
                {
                    let from_coords = positions[from];
                    let to_coords = positions[to];
                    positions.insert(
                        location.clone(),
                        (
                            (from_coords.0 + to_coords.0) / 2,
                            (from_coords.1 + to_coords.1) / 2,
                        ),
                    );
                    false
                }
                Instruction::Between(from, to)
                    if positions.contains_key(location) && positions.contains_key(to) =>
                {
                    let coords = positions[location];
                    let to_coords = positions[to];
                    positions.insert(
                        from.clone(),
                        (
                            (coords.0 + (coords.0 - to_coords.0)),
                            (coords.1 + (coords.1 - to_coords.1)),
                        ),
                    );
                    false
                }
                Instruction::Between(from, to)
                    if positions.contains_key(location) && positions.contains_key(from) =>
                {
                    let from_coords = positions[from];
                    let coords = positions[location];
                    positions.insert(
                        to.clone(),
                        (
                            (coords.0 + (coords.0 - from_coords.0)),
                            (coords.1 + (coords.1 - from_coords.1)),
                        ),
                    );
                    false
                }
                _ => true,
            });

            !is.is_empty()
        });

        if positions.contains_key(&location_to_find) {
            break;
        }
    }

    positions[&location_to_find]
}

fn print_needed_instructions(location_to_find: &str, instructions: &Instructions) {
    let mut instructions = instructions.clone();

    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");

    let mut locations = HashSet::<String>::from_iter(vec![location_to_find.to_string()]);
    let mut locations_vec = vec![location_to_find.to_string()];

    loop {
        println!("LOCATIONS LEN {:?}", locations);

        let Some(l) = locations_vec.pop() else {
            break;
        };
        locations.remove(&l);

        instructions.list.retain(|k, is| {
            let mut to_handle = false;
            for i in is {
                match i {
                    Instruction::At(_) => {}
                    Instruction::From(a, _) if &l == a => {
                        locations.insert(k.to_string());
                        locations_vec.push(k.to_string());
                    }
                    Instruction::From(a, _) if &l == k => {
                        locations.insert(a.to_string());
                        locations_vec.push(a.to_string());
                    }
                    Instruction::Between(a, b) if &l == k => {
                        locations.insert(a.to_string());
                        locations_vec.push(a.to_string());
                        locations.insert(b.to_string());
                        locations_vec.push(b.to_string());
                    }
                    Instruction::Between(a, b) if &l == a => {
                        locations.insert(k.to_string());
                        locations_vec.push(k.to_string());
                        locations.insert(b.to_string());
                        locations_vec.push(b.to_string());
                    }
                    Instruction::Between(a, b) if &l == b => {
                        locations.insert(a.to_string());
                        locations_vec.push(a.to_string());
                        locations.insert(k.to_string());
                        locations_vec.push(k.to_string());
                    }
                    _ => {
                        to_handle = true;
                    }
                }
            }

            to_handle
        });
    }

    println!("INSTRUCTIONS TO REMOVE");
    print_instructions(&instructions);

    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
    println!("======== NEEDED ========");
}

fn print_instructions(instructions: &Instructions) {
    for (l, is) in instructions.list.iter() {
        for i in is {
            match i {
                Instruction::At(coords) => println!("{l} is at {},{}", coords.0, coords.1),
                Instruction::From(a, coords) => {
                    println!("{l} is {},{} from {a}", coords.0, coords.1)
                }
                Instruction::Between(a, b) => println!("{l} is between {a} and {b}"),
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Instructions {
    list: HashMap<Location, Vec<Instruction>>,
}

type Location = String;

#[derive(Debug, Clone, Eq)]
enum Instruction {
    At((isize, isize)),
    From(Location, (isize, isize)),
    Between(Location, Location),
}

impl PartialEq for Instruction {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::At(l0), Self::At(r0)) => l0 == r0,
            (Self::From(l0, l1), Self::From(r0, r1)) => l0 == r0 && l1 == r1,
            (Self::Between(l0, l1), Self::Between(r0, r1)) => {
                l0 == r0 && l1 == r1 || l1 == r0 && l0 == r1
            }
            _ => false,
        }
    }
}

use std::hash::Hash;
impl Hash for Instruction {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Instruction::At(_) => core::mem::discriminant(self).hash(state),
            Instruction::From(_, _) => core::mem::discriminant(self).hash(state),
            Instruction::Between(a, b) => {
                let mut a = a;
                let mut b = b;
                if a > b {
                    (a, b) = (b, a);
                }
                a.hash(state);
                b.hash(state);
            }
        }
    }
}

impl Instructions {
    fn from_input(input: &str) -> Self {
        let mut list = HashMap::new();

        for l in input.trim().lines() {
            let mut parts = l.split_ascii_whitespace();
            let location = parts.next().unwrap().to_string();
            parts.next(); // is
            let instruction = match parts.next().unwrap() {
                "at" => {
                    let (x, y) = parts.next().unwrap().split_once(',').unwrap();
                    Instruction::At((x.parse().unwrap(), y.parse().unwrap()))
                }
                "between" => {
                    let a = parts.next().unwrap().to_string();
                    parts.next(); // and
                    let b = parts.next().unwrap().to_string();
                    Instruction::Between(a, b)
                }
                distance => {
                    let (x, y) = distance.split_once(',').unwrap();
                    parts.next(); // from
                    let a = parts.next().unwrap().to_string();
                    Instruction::From(a, (x.parse().unwrap(), y.parse().unwrap()))
                }
            };
            list.entry(location)
                .or_insert_with(|| vec![])
                .push(instruction);
        }

        Self { list }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), (10185, 13797));
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), (18890, 14567));
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), (0, 0));
    }

    #[test]
    fn test_simplify_between() {
        let mut instructions = Instructions::from_input(
            r"
A is 1,2 from W
C is between F and E
C is between D and E
C is between G and D
D is 1,2 from B
    ",
        );
        simplify(&mut instructions, String::from("F"));

        assert_eq!(instructions.list.len(), 3);
        assert!(instructions.list.contains_key("C"));
        assert_eq!(instructions.list["C"].len(), 1);
        assert_matches!(&instructions.list["C"][0], Instruction::Between(a, b) if a == "F" && b == "E");

        assert!(instructions.list.contains_key("F"));
        assert!(instructions.list.contains_key("A"));
        assert!(!instructions.list.contains_key("D"));
    }

    #[test]
    fn test_simplify_between2() {
        let mut instructions = Instructions::from_input(
            r"
A is between B and C
D is between B and C
E is between C and B
        ",
        );
        let priority = simplify(&mut instructions, String::from("E"));

        assert_eq!(instructions.list.len(), 1);
        assert!(instructions.list.contains_key(&priority));
        assert_eq!(instructions.list[&priority].len(), 1);
        assert_matches!(&instructions.list[&priority][0], Instruction::Between(a, b) if a == "B" && b == "C" || a == "C" && b == "B");
    }

    #[test]
    fn test_simplify_from() {
        let mut instructions = Instructions::from_input(
            r"
A is 1,2 from B
C is between G and A
D is 1,2 from B
",
        );
        let priority = simplify(&mut instructions, String::from("D"));

        assert_eq!(instructions.list.len(), 2);

        assert!(instructions.list.contains_key(&priority));
        assert_eq!(instructions.list[&priority].len(), 1);
        assert_matches!(&instructions.list[&priority][0], Instruction::From(a, _) if a == "B");

        assert!(instructions.list.contains_key("C"));
        assert_eq!(instructions.list["C"].len(), 1);
        assert_matches!(&instructions.list["C"][0], Instruction::Between(a, b) if a == "G" && b == &priority);
    }

    #[test]
    fn test_simplify_all() {
        let mut instructions = Instructions::from_input(
            r"
A is 1,2 from B
C is between F and E
C is between D and E
C is between G and D
D is 1,2 from B
",
        );
        let priority = simplify(&mut instructions, String::from("D"));

        assert_eq!(instructions.list.len(), 2);

        assert!(instructions.list.contains_key(&priority));
        assert_eq!(instructions.list[&priority].len(), 1);
        assert_matches!(&instructions.list[&priority][0], Instruction::From(a, _) if a == "B");

        assert!(instructions.list.contains_key("C"));
        assert_eq!(instructions.list["C"].len(), 1);
        assert_matches!(&instructions.list["C"][0], Instruction::Between(a, b) if a == &priority && b == "E");
    }

    #[test]
    fn test_instruction_equality() {
        let i1 = Instruction::Between(String::from("A"), String::from("B"));
        let i2 = Instruction::Between(String::from("B"), String::from("A"));

        assert_eq!(i1, i2);
        assert_eq!(HashSet::<Instruction>::from_iter(vec![i1, i2]).len(), 1);
    }
}
