use crate::Solution;
use crate::aoclib::grid;

pub struct D3 {}

const TREE: &char = &'#';
fn detect_squares_orthogonal(grid: &grid::Grid<char>, x: usize, y: usize) -> i32 {
    let mut squares = 0;
    let max_offset = match grid.width() - x < grid.height() - y {
        true => grid.width() - x,
        false => grid.height() - y,
    };

    for offset in 1..max_offset {
        if grid.element_at(x + offset, y).unwrap() == TREE
            && grid.element_at(x, y + offset).unwrap() == TREE
            && grid.element_at(x + offset, y + offset).unwrap() == TREE
        {
            squares += 1
        };
    }

    return squares;
}

impl Solution for D3 {
    fn solve_part_1(&self, input: &String) -> String {
        let grid = grid::new_from_string(input.clone());
        let mut squares = 0;

        for y in 0..grid.height() - 1 {
            for x in 0..grid.width() - 1 {
                if grid.element_at(x, y).unwrap() == TREE {
                    squares += detect_squares_orthogonal(&grid, x, y)
                }
            }
        }
        return squares.to_string();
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
        let input = crate::read_test_input(2026, 3)?;

        let solver = D3 {};

        assert_eq!(solver.solve_part_1(&input), "1");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 3)?;

        let solver = D3 {};

        assert_eq!(solver.solve_part_2(&input), "5");
        Ok(())
    }
}
