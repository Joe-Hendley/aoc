use crate::Solution;

mod d1;
use d1::D1;
mod d2;
use d2::D2;
mod d3;
use d3::D3;
mod d4;
use d4::D4;
mod d5;
use d5::D5;
mod d6;
use d6::D6;
mod d7;
use d7::D7;
mod d8;
use d8::D8;
mod d9;
use d9::D9;
mod d10;
use d10::D10;
mod d11;
use d11::D11;

pub fn get_solver(day: usize) -> Option<Box<dyn Solution>> {
    return match day {
        1 => Some(Box::new(D1 {})),
        2 => Some(Box::new(D2 {})),
        3 => Some(Box::new(D3 {})),
        4 => Some(Box::new(D4 {})),
        5 => Some(Box::new(D5 {})),
        6 => Some(Box::new(D6 {})),
        7 => Some(Box::new(D7 {})),
        8 => Some(Box::new(D8 {})),
        9 => Some(Box::new(D9 {})),
        10 => Some(Box::new(D10 {})),
        11 => Some(Box::new(D11 {})),
        _ => None,
    };
}
