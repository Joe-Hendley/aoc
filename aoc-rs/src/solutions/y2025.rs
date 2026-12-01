use crate::Solution;

mod d1;
pub use d1::D1;

pub fn get_solver(day: usize) -> Option<Box<dyn Solution>> {
    return match day {
        1 => Some(Box::new(D1 {})),
        _ => None,
    };
}
