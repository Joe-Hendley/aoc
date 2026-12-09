use itertools::Itertools;
use std::collections::HashMap;

use crate::Solution;

pub struct D1 {}

fn solve(input: &String, asc: bool) -> i32 {
    let mut ids = HashMap::new();
    input
        .split("\n")
        .map(|s| s.parse::<i32>().unwrap())
        .for_each(|id| {
            ids.entry(id).and_modify(|n| *n += 1).or_insert(1);
        });

    let idcounts: Vec<(&i32, &i32)> = ids.iter().sorted_by(|a, b| b.1.cmp(a.1)).collect();

    let slice = match asc {
        true => idcounts[0..3].to_vec(),
        false => idcounts[idcounts.len() - 3..idcounts.len()].to_vec(),
    };

    return slice.iter().fold(1, |acc, idcount| acc * idcount.0);
}

impl Solution for D1 {
    fn solve_part_1(&self, input: &String) -> String {
        solve(input, true).to_string()
    }

    fn solve_part_2(&self, input: &String) -> String {
        solve(input, false).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_1(&input), "186276");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_2(&input), "193050");
        Ok(())
    }
}
