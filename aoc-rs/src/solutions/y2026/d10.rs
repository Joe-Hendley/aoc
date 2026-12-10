use crate::Solution;
use crate::aoclib::grid::{Grid, new_from_nested_vecs};

pub struct D10 {}

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum SquareType {
    Crystal,
    Path,
    Robot,
    Shelter,
}

fn to_square_type(c: char) -> SquareType {
    return match c {
        '#' => SquareType::Crystal,
        '.' => SquareType::Path,
        '@' => SquareType::Robot,
        'S' => SquareType::Shelter,
        _ => {
            panic!("unexpected grid char {c}")
        }
    };
}

#[derive(Clone)]
struct MapSquare {
    char: char,
    square_type: SquareType,
    visited: bool,
}

fn to_map_square(c: char) -> MapSquare {
    return MapSquare {
        char: c,
        square_type: to_square_type(c),
        visited: false,
    };
}

struct Region {
    grid: Grid<MapSquare>,
    robots: Vec<(usize, usize)>,
}

fn parse_region(input: String) -> Region {
    let raw_contents: Vec<Vec<MapSquare>> = input
        .lines()
        .map(|line| return line.chars().map(|c| to_map_square(c)).collect())
        .collect();

    let grid = new_from_nested_vecs(raw_contents);
    let robots =
        grid.filtered_element_locations(|map_square| map_square.square_type == SquareType::Robot);

    return Region {
        grid: grid,
        robots: robots,
    };
}

fn shortest_shelter_all_robots(region: Region) -> i32 {
    // TODO: djikstra
    return region.robots.iter().map(|_r| return 1).sum();
}

impl Solution for D10 {
    fn solve_part_1(&self, input: &String) -> String {
        return input
            .split("\n\n")
            .map(|raw_region| parse_region(raw_region.to_string()))
            .map(|region| shortest_shelter_all_robots(region))
            .product::<i32>()
            .to_string();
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
        let input = crate::read_test_input(2026, 10)?;

        let solver = D10 {};

        assert_eq!(solver.solve_part_1(&input), "0");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 10)?;

        let solver = D10 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
