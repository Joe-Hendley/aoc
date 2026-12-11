use crate::Solution;

pub struct D11 {}

enum Instruction {
    AddVToAcc(i64, Condition),
    SubAccFromV(i64, Condition),
}

type Condition = Box<dyn Fn(i64) -> bool>;

fn parse_instruction(s: &str) -> Instruction {
    let parts: Vec<&str> = s.split(" if ").collect();
    let conditional = match parts.len() > 1 {
        true => parse_conditional_part(parts[1]),
        false => Box::new(|_| return true),
    };

    return parse_instruction_part(parts[0], conditional);
}

fn parse_instruction_part(s: &str, conditional: Condition) -> Instruction {
    let parts: Vec<&str> = s.split(" = ").collect();
    if parts[1].ends_with("- acc") {
        return Instruction::SubAccFromV(
            parts[1]
                .strip_suffix(" - acc")
                .unwrap()
                .parse::<i64>()
                .unwrap(),
            conditional,
        );
    }

    return Instruction::AddVToAcc(
        parts[1]
            .strip_prefix("acc + ")
            .unwrap()
            .parse::<i64>()
            .unwrap(),
        conditional,
    );
}

fn parse_conditional_part(s: &str) -> Condition {
    if let Some(n) = s.strip_prefix("acc < ") {
        let n: i64 = n.parse().unwrap();
        return Box::new(move |acc| acc < n);
    } else {
        let n: i64 = s.strip_prefix("acc > ").unwrap().parse().unwrap();
        return Box::new(move |acc| acc > n);
    }
}

impl Solution for D11 {
    fn solve_part_1(&self, input: &String) -> String {
        let mut acc = 2026;
        input
            .lines()
            .map(|l| parse_instruction(l))
            .for_each(|i| match i {
                Instruction::AddVToAcc(v, c) => {
                    if c(acc) {
                        acc += v
                    }
                }
                Instruction::SubAccFromV(v, c) => {
                    if c(acc) {
                        acc = v - acc
                    }
                }
            });

        acc.to_string()
    }

    fn solve_part_2(&self, _input: &String) -> String {
        return 0.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 11)?;

        let solver = D11 {};

        assert_eq!(solver.solve_part_1(&input), "3545");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 11)?;

        let solver = D11 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
