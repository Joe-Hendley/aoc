use std::error::Error;
use std::path::Path;
use std::{env, fs, io};

pub mod aoclib;
pub mod solutions;

pub trait Solution {
    fn solve_part_1(&self, input: &String) -> String;
    fn solve_part_2(&self, input: &String) -> String;
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let year: usize = args[1].parse().expect("Year not a number!");
    let day: usize = args[2].parse().expect("Day not a number!");

    let input = match read_input(year, day) {
        Ok(input) => input,
        Err(e) => {
            return Err(format!("couldn't find input for {year} d{day}: {e}\n").into());
        }
    };

    let solver = match get_solver(year, day) {
        Some(solver) => solver,
        None => {
            return Err(format!("couldn't find solver for {year} d{day}\n").into());
        }
    };

    let p1 = solver.solve_part_1(&input);
    println!("{}", p1);
    let p2 = solver.solve_part_2(&input);
    println!("{}", p2);

    Ok(())
}

fn read_input(year: usize, day: usize) -> Result<String, io::Error> {
    let input_string = format!("./../input/{year}/{day}.txt");

    let input_path = Path::new(&input_string);

    let _result = match fs::read_to_string(input_path) {
        Ok(input) => return Ok(input),
        Err(e) => return Err(e),
    };
}

pub fn read_test_input(year: usize, day: usize) -> Result<String, io::Error> {
    let input_string = format!("./../testinput/{year}/{day}.txt");

    let input_path = Path::new(&input_string);

    let _result = match fs::read_to_string(input_path) {
        Ok(input) => return Ok(input),
        Err(e) => return Err(e),
    };
}

fn get_solver(year: usize, day: usize) -> Option<Box<dyn Solution>> {
    return match year {
        2025 => solutions::y2025::get_solver(day),
        2026 => solutions::y2026::get_solver(day),
        _ => None,
    };
}
