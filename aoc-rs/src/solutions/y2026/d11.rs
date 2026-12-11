use crate::Solution;

pub struct D11 {}

enum Instruction {
    AddVToAcc(i64, Conditional),
    SubAccFromV(i64, Conditional),
}

enum Conditional {
    Always,
    AccLessThan(i64),
    AccGreaterThan(i64),
}

impl Conditional {
    fn apply(&self, acc: i64) -> bool {
        match self {
            Conditional::Always => true,
            Conditional::AccLessThan(n) => acc < *n,
            Conditional::AccGreaterThan(n) => acc > *n,
        }
    }
}

type Condition = Box<dyn Fn(i64) -> bool>;

fn parse_instruction(s: &str) -> Instruction {
    let parts: Vec<&str> = s.split(" if ").collect();
    let conditional = match parts.len() > 1 {
        true => parse_conditional_part(parts[1]),
        false => Conditional::Always,
    };

    return parse_instruction_part(parts[0], conditional);
}

fn parse_instruction_part(s: &str, conditional: Conditional) -> Instruction {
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

fn parse_conditional_part(s: &str) -> Conditional {
    if let Some(n) = s.strip_prefix("acc < ") {
        let n: i64 = n.parse().unwrap();
        return Conditional::AccLessThan(n);
    } else {
        let n: i64 = s.strip_prefix("acc > ").unwrap().parse().unwrap();
        return Conditional::AccGreaterThan(n);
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
                    if c.apply(acc) {
                        acc += v
                    }
                }
                Instruction::SubAccFromV(v, c) => {
                    if c.apply(acc) {
                        acc = v - acc
                    }
                }
            });

        acc.to_string()
    }

    fn solve_part_2(&self, _input: &String) -> String {
        let mut locations: Vec<i64> = vec![2026];
        _input
            .lines()
            .map(|l| parse_instruction(l))
            .rev()
            .for_each(|i| match i {
                Instruction::AddVToAcc(v, c) => match c {
                    Conditional::Always => {
                        locations = locations.iter().map(|acc| acc - v).collect()
                    }
                    Conditional::AccLessThan(_) => todo!(),
                    Conditional::AccGreaterThan(_) => todo!(),
                },
                Instruction::SubAccFromV(v, c) => match c {
                    Conditional::Always => {
                        locations = locations.iter().map(|acc| v - acc).collect()
                    }
                    Conditional::AccLessThan(_) => todo!(),
                    Conditional::AccGreaterThan(_) => todo!(),
                },
            });

        return locations.len().to_string();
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
