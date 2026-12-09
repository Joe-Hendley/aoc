use std::{collections::HashMap, error::Error};

use crate::Solution;

pub struct D5 {}

struct Append(i32);
impl Instruction for Append {
    fn do_operation(&self, input: i32) -> i32 {
        return input * 10 + (self.0);
    }
}
struct Multiply(i32);
impl Instruction for Multiply {
    fn do_operation(&self, input: i32) -> i32 {
        return input * self.0;
    }
}
struct Divide(i32);
impl Instruction for Divide {
    fn do_operation(&self, input: i32) -> i32 {
        return input / self.0;
    }
}
struct Replace(i32, i32);
impl Instruction for Replace {
    fn do_operation(&self, input: i32) -> i32 {
        let s = input.to_string();
        return s
            .replace(&self.0.to_string(), &self.1.to_string())
            .parse::<i32>()
            .unwrap();
    }
}
struct Octal;
impl Instruction for Octal {
    fn do_operation(&self, input: i32) -> i32 {
        return format!("{input:o}").parse::<i32>().unwrap();
    }
}
struct Backspace;
impl Instruction for Backspace {
    fn do_operation(&self, input: i32) -> i32 {
        return input / 10;
    }
}

trait Instruction {
    fn do_operation(&self, input: i32) -> i32;
}

fn parse_instruction(raw: &str) -> Result<Box<dyn Instruction>, Box<dyn Error>> {
    let stripped = raw.strip_circumfix("[", "]").unwrap();
    match stripped {
        "oct" => return Ok(Box::new(Octal)),
        "bksp" => {
            return Ok(Box::new(Backspace));
        }
        _ => (),
    }

    if stripped.contains("->") {
        let mut split = stripped.split("->");
        let a = match split.next().unwrap().parse::<i32>() {
            Ok(a) => a,
            Err(_) => return Err(format!("cannot parse operation {}", raw).into()),
        };
        let b = match split.next().unwrap().parse::<i32>() {
            Ok(b) => b,
            Err(_) => return Err(format!("cannot parse operation {}", raw).into()),
        };
        return Ok(Box::new(Replace(a, b)));
    }

    if stripped.starts_with("*") {
        match stripped.strip_prefix("*").unwrap().parse::<i32>() {
            Ok(v) => return Ok(Box::new(Multiply(v))),
            Err(_) => return Err(format!("cannot parse operation {}", raw).into()),
        }
    }

    if stripped.starts_with("/") {
        match stripped.strip_prefix("/").unwrap().parse::<i32>() {
            Ok(v) => return Ok(Box::new(Divide(v))),
            Err(_) => return Err(format!("cannot parse operation {}", raw).into()),
        }
    }

    match stripped.parse::<i32>() {
        Ok(v) => return Ok(Box::new(Append(v))),
        Err(_) => return Err(format!("cannot parse operation {}", raw).into()),
    }
}

fn apply_instructions(instructions: &Vec<Box<dyn Instruction>>, start: i32) -> Vec<i32> {
    return instructions.iter().map(|i| i.do_operation(start)).collect();
}

impl Solution for D5 {
    fn solve_part_1(&self, input: &String) -> String {
        let instructions: Vec<Box<dyn Instruction>> = input
            .split(" ")
            .map(|i| parse_instruction(i).unwrap())
            .collect();

        let mut results = vec![0];
        let num_presses = 3;
        for _ in 0..num_presses {
            let new_results: Vec<i32> = results
                .iter()
                .map(|r| {
                    return apply_instructions(&instructions, *r);
                })
                .flatten()
                .collect();

            results = new_results
        }

        let mut unique_results = HashMap::new();

        results.iter().for_each(|r| {
            unique_results.insert(*r, true);
        });

        let s: i32 = unique_results.keys().sum();
        return s.to_string();
    }

    // slow
    fn solve_part_2(&self, input: &String) -> String {
        let instructions: Vec<Box<dyn Instruction>> = input
            .split(" ")
            .map(|i| parse_instruction(i).unwrap())
            .collect();

        let mut unique_results = HashMap::new();
        unique_results.insert(0, true);

        let mut numbers_to_visit = vec![0];

        while numbers_to_visit.len() > 0 {
            let new_numbers_to_visit: Vec<i32> = numbers_to_visit
                .iter()
                .map(|r| {
                    return apply_instructions(&instructions, *r);
                })
                .flatten()
                .filter(|r| *r < 10000)
                .filter(|r| !unique_results.contains_key(r))
                .collect();

            numbers_to_visit.iter().for_each(|r| {
                unique_results.insert(*r, true);
            });

            numbers_to_visit = new_numbers_to_visit
        }

        let s: i32 = unique_results.keys().sum();
        return s.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 5)?;

        let solver = D5 {};

        assert_eq!(solver.solve_part_1(&input), "4268");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 5)?;

        let solver = D5 {};

        assert_eq!(solver.solve_part_2(&input), "35332647");
        Ok(())
    }
}
