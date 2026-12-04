// https://adventofcode.com/2026/day/4

pub fn solution_part1(input: &str) -> usize {
    input.trim().lines().map(min_instructions).sum()
}

pub fn solution_part2(input: &str) -> usize {
    min_instructions(&input.trim().replace('\n', ""))
}

fn min_instructions(bar_code: &str) -> usize {
    let bar_code = bar_code.bytes().collect::<Vec<_>>();
    let bar_code_len = bar_code.len();
    let mut instructions_len = 0;
    let mut instructions = vec![];

    loop {
        instructions_len += 1;
        instructions.resize(instructions_len, 0);
        instructions[..instructions_len].copy_from_slice(&bar_code[..instructions_len]);

        for bar_code_index in (instructions_len - 1)..bar_code_len {
            let instruction_index = bar_code_index % instructions_len;
            let mut instruction = instructions[instruction_index];
            let color = bar_code[bar_code_index];

            if instruction == b'?' && instruction != color {
                instructions[instruction_index] = color;
                instruction = instructions[instruction_index];
            }

            if color == b'?' || instruction == color {
                if bar_code_index == bar_code_len - 1 {
                    return instructions_len;
                } else {
                    continue;
                }
            }

            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(solution_part1(EXAMPLE), 16);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solution_part1(INPUT), 8064);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solution_part2(EXAMPLE2), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solution_part2(INPUT), 1640);
    }
}
