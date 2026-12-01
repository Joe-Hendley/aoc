use crate::Solution;

pub struct DX {}

impl Solution for DX {
    fn solve_part_1(&self, _input: &String) -> i32 {
        return 0;
    }

    fn solve_part_2(&self, _input: &String) -> i32 {
        return 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, -1)?;

        let solver = DX {};

        assert_eq!(solver.solve_part_1(&input), 0);
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, -1)?;

        let solver = DX {};

        assert_eq!(solver.solve_part_2(&input), 0);
        Ok(())
    }
}
