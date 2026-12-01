use std::collections::HashMap;

use crate::Solution;

pub struct D1 {}

impl Solution for D1 {
    fn solve_part_1(&self, input: &String) -> i32 {
        let mut ids = HashMap::new();
        for id in input.split("\n").map(|s| s.parse::<i32>().unwrap()) {
            ids.entry(id).and_modify(|n| *n += 1).or_insert(1);
        }

        let mut idcounts = Vec::new();
        for (id, count) in ids.iter() {
            idcounts.push((id, count));
        }

        idcounts.sort_by(|a, b| b.1.cmp(a.1));

        return idcounts[0..3]
            .iter()
            .fold(1, |acc, idcount| acc * idcount.0);
    }

    fn solve_part_2(&self, input: &String) -> i32 {
        let mut ids = HashMap::new();
        for id in input.split("\n").map(|s| s.parse::<i32>().unwrap()) {
            ids.entry(id).and_modify(|n| *n += 1).or_insert(1);
        }

        let mut idcounts = Vec::new();
        for (id, count) in ids.iter() {
            idcounts.push((id, count));
        }

        idcounts.sort_by(|a, b| a.1.cmp(b.1));

        return idcounts[0..3]
            .iter()
            .fold(1, |acc, idcount| acc * idcount.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_1(&input), 186276);
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_2(&input), 193050);
        Ok(())
    }
}
