use crate::Solution;

pub struct D8 {}

impl Solution for D8 {
    fn solve_part_1(&self, _input: &String) -> String {
        return 0.to_string();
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
        let input = crate::read_test_input(2026, 8)?;

        let solver = D8 {};

        assert_eq!(solver.solve_part_1(&input), "0");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 8)?;

        let solver = D8 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
