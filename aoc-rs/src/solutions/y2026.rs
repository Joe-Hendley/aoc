use crate::Solution;

mod d1;
use d1::D1;
mod d2;
use d2::D2;
mod d3;
use d3::D3;

pub fn get_solver(day: usize) -> Option<Box<dyn Solution>> {
    return match day {
        1 => Some(Box::new(D1 {})),
        2 => Some(Box::new(D2 {})),
        3 => Some(Box::new(D3 {})),
        _ => None,
    };
}
