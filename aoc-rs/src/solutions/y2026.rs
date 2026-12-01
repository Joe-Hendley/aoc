use crate::Solution;

mod d1;
pub use d1::D1;
mod d2;
pub use d2::D2;

pub fn get_solver(day: usize) -> Option<Box<dyn Solution>> {
    return match day {
        1 => Some(Box::new(D1 {})),
        2 => Some(Box::new(D2 {})),
        _ => None,
    };
}
