use crate::Solution;

pub struct D3 {}

// TODO: genericise
fn new_char_grid_from_string(contents: String) -> CharGrid {
    let split: Vec<&str> = contents.lines().collect();

    return CharGrid {
        height: split.len(),
        width: split[0].len(),
        contents: split.join("").chars().collect(),
    };
}

struct CharGrid {
    height: usize,
    width: usize,
    contents: Vec<char>,
}

impl CharGrid {
    fn element_at(&self, x: usize, y: usize) -> char {
        return self.contents[x + (y * self.width)];
    }

    fn width(&self) -> usize {
        return self.width;
    }

    fn height(&self) -> usize {
        return self.height;
    }
}

const TREE: char = '#';
fn detect_squares(grid: &CharGrid, x: usize, y: usize) -> i32 {
    let mut squares = 0;
    let max_offset = match grid.width() - x < grid.height() - y {
        true => grid.width() - x,
        false => grid.height - y,
    };

    for offset in 1..max_offset {
        if grid.element_at(x + offset, y) == TREE
            && grid.element_at(x, y + offset) == TREE
            && grid.element_at(x + offset, y + offset) == TREE
        {
            squares += 1
        };
    }

    return squares;
}

impl Solution for D3 {
    fn solve_part_1(&self, input: &String) -> String {
        let grid = new_char_grid_from_string(input.clone());
        let mut squares = 0;

        for y in 0..grid.height() - 1 {
            for x in 0..grid.width() - 1 {
                if grid.element_at(x, y) == TREE {
                    squares += detect_squares(&grid, x, y)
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
