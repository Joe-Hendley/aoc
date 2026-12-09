use crate::Solution;

// this file is a smooth-brain implementation of 2025 D1 to make sure the rust harness sorta works; rather than being clever

pub struct D1 {}

impl Solution for D1 {
    fn solve_part_1(&self, input: &String) -> String {
        let mut result = 0;
        input
            .split("\n")
            .map(|x| parse_command(x))
            .fold(50, |position, diff| {
                if (diff + position) % 100 == 0 {
                    result += 1
                };
                return diff + position;
            });

        return result.to_string();
    }

    fn solve_part_2(&self, input: &String) -> String {
        let mut result = 0;
        input
            .split("\n")
            .map(|x| parse_command(x))
            .fold(50, |position, diff| {
                result += count_clicks(position, diff);
                return get_bounded_position(diff + position);
            });

        return result.to_string();
    }
}

fn parse_command(s: &str) -> i32 {
    if s.len() < 2 {
        return 0;
    };

    let magnitude: i32 = s[1..].parse().unwrap();

    match &s[0..1] {
        "L" => return -magnitude,
        "R" => return magnitude,
        _ => return 0,
    }
}

fn get_bounded_position(mut position: i32) -> i32 {
    while position < 0 {
        position += 100
    }

    return position % 100;
}

fn count_clicks(position: i32, diff: i32) -> i32 {
    if diff > 0 {
        return count_clicks_positive_diff(position, diff);
    }
    if diff < 0 {
        return count_clicks_negative_diff(position, diff);
    }
    return 0;
}

fn count_clicks_positive_diff(position: i32, mut diff: i32) -> i32 {
    let mut result = 0;
    while diff > 99 {
        result += 1;
        diff -= 100;
    }

    if (position + diff) > 99 {
        result += 1
    }

    return result;
}

fn count_clicks_negative_diff(position: i32, mut diff: i32) -> i32 {
    let mut result = 0;
    while diff < -99 {
        result += 1;
        diff += 100;
    }

    if (position != 0) && (position + diff) < 1 {
        result += 1
    }

    return result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2025, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_1(&input), "3");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2025, 1)?;

        let solver = D1 {};

        assert_eq!(solver.solve_part_2(&input), "6");
        Ok(())
    }
}
