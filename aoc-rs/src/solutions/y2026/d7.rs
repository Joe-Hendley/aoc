use std::collections::HashMap;

use crate::Solution;

pub struct D7 {}

#[derive(Debug)]
enum Instruction {
    Coord { x: i32, y: i32 },
    From { x: i32, y: i32, origin: String },
    Between { a: String, b: String },
}

impl Instruction {
    fn get_coord(&self, instructions: &HashMap<String, Instruction>) -> (i32, i32) {
        match self {
            Instruction::Coord { x, y } => return (*x, *y),
            Instruction::From { x, y, origin } => {
                let (x_0, y_0) = match instructions.get(origin) {
                    Some(i) => i.get_coord(instructions),
                    None => panic!("key {} not found from instruction {:?}", origin, self),
                };
                return (x_0 + x, y_0 + y);
            }
            Instruction::Between { a, b } => {
                let (x_a, y_a) = match instructions.get(a) {
                    Some(i) => i.get_coord(instructions),
                    None => panic!("key {} not found from instruction {:?}", a, self),
                };
                let (x_b, y_b) = match instructions.get(b) {
                    Some(i) => i.get_coord(instructions),
                    None => panic!("key {} not found from instruction {:?}", b, self),
                };
                return (((x_a + x_b) / 2), ((y_a + y_b) / 2));
            }
        }
    }
}

fn parse_instruction(line: &str) -> (String, Instruction) {
    let mut split = line.split(" is ");
    let id = split.next().unwrap();
    let raw_instruction = split.next().unwrap();

    if raw_instruction.starts_with("at ") {
        let vals: Vec<i32> = raw_instruction
            .trim_prefix("at ")
            .split(",")
            .map(|s| s.parse::<i32>().unwrap())
            .collect();

        return (
            id.to_string(),
            Instruction::Coord {
                x: vals[0],
                y: vals[1],
            },
        );
    }

    if raw_instruction.starts_with("between ") {
        let vals: Vec<&str> = raw_instruction
            .trim_prefix("between ")
            .split(" and ")
            .collect();

        return (
            id.to_string(),
            Instruction::Between {
                a: vals[0].to_string(),
                b: vals[1].to_string(),
            },
        );
    }

    let mut vals = raw_instruction.split(" from ");
    let numeric_vals: Vec<&str> = vals.next().unwrap().split(",").collect();
    let origin = vals.next().unwrap();

    return (
        id.to_string(),
        Instruction::From {
            x: parse_i32_with_prefix(numeric_vals[0]),
            y: parse_i32_with_prefix(numeric_vals[1]),
            origin: origin.to_string(),
        },
    );
}

fn parse_i32_with_prefix(s: &str) -> i32 {
    if s.starts_with("+") {
        return s.strip_prefix("+").unwrap().parse::<i32>().unwrap();
    } else if s.starts_with("-") {
        return -s.strip_prefix("-").unwrap().parse::<i32>().unwrap();
    } else {
        panic!("invalid string {}", s)
    }
}

fn parse_instructions(input: &String) -> HashMap<String, Instruction> {
    // need to refactor this to hold all information about a location - such as the locations it's used to find
    // so if there are no direct instructions, you can derive it from known values?
    let mut instructions = HashMap::new();
    input.lines().for_each(|l| {
        let (id, i) = parse_instruction(l);
        instructions.insert(id, i);
    });

    return instructions;
}

impl Solution for D7 {
    fn solve_part_1(&self, input: &String) -> String {
        let instructions = parse_instructions(input);

        let (x, y) = instructions["SHOVEL"].get_coord(&instructions);

        return format!("{},{}", x, y);
    }

    fn solve_part_2(&self, _input: &String) -> String {
        // it's not this easy - I need to use duplicate locations to derive the coordinates for unknown locations
        let mut instructions = HashMap::new();
        _input.lines().for_each(|l| {
            let (id, i) = parse_instruction(l);
            instructions.insert(id, i);
        });

        let (x, y) = instructions["X"].get_coord(&instructions);

        return format!("{},{}", x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 7)?;

        let solver = D7 {};

        assert_eq!(solver.solve_part_1(&input), "10185,13797");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 7)?;

        let solver = D7 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
