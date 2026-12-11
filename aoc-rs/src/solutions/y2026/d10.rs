use std::collections::HashMap;

use crate::Solution;
use crate::aoclib::grid::{Grid, dirs, new_from_nested_vecs};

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
    square_type: SquareType,
    visited: bool,
    distance: i32,
}

fn walk_to_shelter(
    grid: &mut Grid<MapSquare>,
    unvisited: &mut HashMap<(usize, usize), i32>,
    x: usize,
    y: usize,
    current_steps: i32,
) -> Option<i32> {
    let square = match grid.element_at(x, y) {
        Some(square) => square,
        None => panic!("walked to empty square at {x} {y}"),
    };

    if square.square_type == SquareType::Shelter {
        return Some(current_steps);
    }

    unvisited.remove(&(x, y));

    let mut square = square.clone();

    square.distance = current_steps;
    square.visited = true;
    grid.insert(x, y, square).unwrap();

    // get valid unvisited nodes from square
    dirs()
        .iter()
        // get all neighbouring elements
        .filter_map(|dir| match grid.element_in_dir(x, y, *dir) {
            Some(sq) => Some((dir, sq)),
            None => None,
        })
        // filter by unvisited
        .filter(|(_dir, sq)| !sq.visited)
        // filter by square type
        .filter(|(_dir, sq)| {
            sq.square_type == SquareType::Path || sq.square_type == SquareType::Shelter
        })
        // add to unvisited set
        .for_each(|(dir, _sq)| {
            let (dx, dy) = dir.offset();
            let (x1, y1) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
            unvisited
                .entry((x1, y1))
                .and_modify(|d| {
                    if *d < current_steps + 1 {
                        *d = current_steps + 1
                    }
                })
                .or_insert(current_steps + 1);
        });

    let mut unvisited_list: Vec<(&(usize, usize), &i32)> = unvisited.iter().collect();
    if unvisited_list.len() == 0 {
        return None;
    }

    unvisited_list.sort_by(|a, b| a.1.cmp(b.1));
    let (next_coords, next_steps) = unvisited_list[0];

    return walk_to_shelter(
        grid,
        &mut unvisited.clone(),
        next_coords.0,
        next_coords.1,
        *next_steps,
    );
}

fn to_map_square(c: char) -> MapSquare {
    return MapSquare {
        square_type: to_square_type(c),
        visited: false,
        distance: i32::MAX,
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
    let mut steps = 0;
    for (x, y) in region.robots {
        let mut grid = region.grid.clone();
        let mut unvisited = HashMap::new();
        match walk_to_shelter(&mut grid, &mut unvisited, x, y, 0) {
            Some(n) => steps += n,
            None => panic!("no path found!"),
        };
    }

    steps
}

impl Solution for D10 {
    fn solve_part_1(&self, input: &String) -> String {
        return input
            .split("\n\n")
            .map(|raw_region| parse_region(raw_region.to_string()))
            .map(|region| shortest_shelter_all_robots(region) as i64)
            .product::<i64>()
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

        assert_eq!(solver.solve_part_1(&input), "48384");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 10)?;

        let solver = D10 {};

        assert_eq!(solver.solve_part_2(&input), "11,424");
        Ok(())
    }
}
