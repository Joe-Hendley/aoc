use std::collections::HashMap;

use crate::{
    Solution,
    aoclib::grid::{self, Dir},
};

fn get_root_cost(c: char) -> i32 {
    return match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    };
}

fn get_position_factor(x: usize, y: usize) -> u64 {
    return 1 + (1 * y as u64) + (1000 * x as u64);
}

fn is_valid_conn_going(c: char, d: Dir) -> bool {
    return match d {
        Dir::Up => ['.', '|', 'F', '7'].contains(&c),
        Dir::Down => ['.', '|', 'L', 'J'].contains(&c),
        Dir::Left => ['.', '-', 'F', 'L'].contains(&c),
        Dir::Right => ['.', '-', '7', 'J'].contains(&c),
    };
}

fn get_trace(dirs: Vec<&Dir>) -> char {
    if dirs.contains(&&Dir::Up) && dirs.contains(&&Dir::Down) {
        return '|';
    } else if dirs.contains(&&Dir::Up) && dirs.contains(&&Dir::Left) {
        return 'J';
    } else if dirs.contains(&&Dir::Up) && dirs.contains(&&Dir::Right) {
        return 'L';
    } else if dirs.contains(&&Dir::Down) && dirs.contains(&&Dir::Left) {
        return '7';
    } else if dirs.contains(&&Dir::Down) && dirs.contains(&&Dir::Right) {
        return 'F';
    } else if dirs.contains(&&Dir::Left) && dirs.contains(&&Dir::Right) {
        return '-';
    }

    panic!()
}

pub struct D9 {}

impl Solution for D9 {
    fn solve_part_1(&self, input: &String) -> String {
        // need to enforce that existing traces _MUST_ connect whereas '.' is only a possible connection
        let mut board = grid::new_from_string(input.clone());
        let mut last_placed = 1;
        while last_placed > 0 {
            last_placed = 0;
            for y in 0..board.height() {
                for x in 0..board.width() {
                    if *board.element_at(x, y).unwrap() == '.' {
                        let mut valid_dirs = HashMap::new();
                        for dir in grid::dirs() {
                            match board.element_in_dir(x, y, dir) {
                                Some(c) => {
                                    if is_valid_conn_going(*c, dir) {
                                        valid_dirs.insert(dir, ());
                                    }
                                }
                                None => (),
                            }
                        }

                        if y == 0 && x == 1 {
                            println!("valid: {:?}", valid_dirs);
                        }

                        if valid_dirs.len() == 2 {
                            board
                                .insert(x, y, get_trace(valid_dirs.keys().collect()))
                                .unwrap();
                            last_placed += 1;
                        }
                    }
                }
            }
            println!("{}", last_placed)
        }

        println!("{}", board.to_string());

        let mut total_cost: u64 = 0;
        for y in 0..board.height() {
            for x in 0..board.width() {
                total_cost += get_root_cost(*board.element_at(x, y).unwrap()) as u64
                    * get_position_factor(x, y);
            }
        }

        return total_cost.to_string();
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
        let input = crate::read_test_input(2026, 9)?;

        let solver = D9 {};

        assert_eq!(solver.solve_part_1(&input), "290521");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 9)?;

        let solver = D9 {};

        assert_eq!(solver.solve_part_2(&input), "0");
        Ok(())
    }
}
