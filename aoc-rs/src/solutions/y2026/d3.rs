use crate::Solution;

pub struct D3 {}

// TODO: genericise
fn new_char_grid_from_string(contents: String) -> CharGrid {
    let split: Vec<&str> = contents.split("\n\n").collect();

    return CharGrid {
        height: split.len(),
        width: split[0].len(),
        contents: contents.chars().collect(),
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
        println!("{}", offset);
        if grid.element_at(x + offset, y) == TREE
            && grid.element_at(x, y + offset) == TREE
            && grid.element_at(x + offset, y + offset) == TREE
        {
            println!("{} {} {}", x, y, offset);
            squares += 1
        };
    }

    return squares;
}

impl Solution for D3 {
    fn solve_part_1(&self, input: &String) -> i32 {
        let grid = new_char_grid_from_string(input.clone());
        let mut squares = 0;
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                print!("{}", grid.element_at(x, y))
            }
        }

        for y in 0..grid.height() - 1 {
            for x in 0..grid.width() - 1 {
                if grid.element_at(x, y) == TREE {
                    squares += detect_squares(&grid, x, y)
                }
            }
        }
        return squares;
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
        let test_data = vec![(
            "#.###
.##.#
##.##
.#.#.
.##.#
",
            1,
        )];

        let solver = D3 {};
        test_data.iter().for_each(|(input, expected_result)| {
            assert_eq!(solver.solve_part_1(&input.to_string()), *expected_result)
        });

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let test_data = vec![("", 0)];

        let solver = D3 {};
        test_data.iter().for_each(|(input, expected_result)| {
            assert_eq!(
                solver.solve_part_2(&input.to_string()),
                *expected_result,
                "{}",
                input
            )
        });

        Ok(())
    }
}
