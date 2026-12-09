use std::collections::HashMap;

use crate::Solution;

pub struct D2 {}

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn waypoint_index(c: char) -> i32 {
    return WAYPOINTS.iter().enumerate().find(|i| i.1 == &c).unwrap().0 as i32;
}

fn distance(current_waypoint: char, next_waypoint: char) -> i32 {
    let dist = waypoint_index(next_waypoint) - waypoint_index(current_waypoint);
    return match dist < 1 {
        true => dist + WAYPOINTS.len() as i32,
        false => dist,
    };
}

impl Solution for D2 {
    fn solve_part_1(&self, input: &String) -> String {
        let mut total_distance = 0;
        let mut current_waypoint = 'r';
        input.chars().for_each(|waypoint| {
            total_distance += distance(current_waypoint, waypoint);

            current_waypoint = waypoint
        });

        return total_distance.to_string();
    }

    fn solve_part_2(&self, input: &String) -> String {
        let mut total_waypoints = HashMap::new();
        input.chars().for_each(|waypoint| {
            total_waypoints
                .entry(waypoint)
                .and_modify(|n| *n += 1)
                .or_insert(1);
        });

        let mut remaining: Vec<&char> = total_waypoints.keys().collect();
        let mut current_waypoint = 'r';
        let mut total_distance = 0;

        while remaining.len() > 0 {
            let next_waypoint_index = remaining
                .iter()
                .map(|w| distance(current_waypoint, **w))
                .enumerate()
                .max_by(|a, b| a.1.cmp(&b.1))
                .unwrap()
                .0;

            let next_waypoint = remaining[next_waypoint_index];
            total_distance += distance(current_waypoint, *next_waypoint)
                + (WAYPOINTS.len() as i32 * (total_waypoints[&next_waypoint] - 1));

            current_waypoint = *remaining.remove(next_waypoint_index);
        }

        return total_distance.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let test_data = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        let solver = D2 {};
        test_data.iter().for_each(|(input, expected_result)| {
            assert_eq!(
                solver.solve_part_1(&input.to_string()),
                *expected_result.to_string()
            )
        });

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let test_data = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        let solver = D2 {};
        test_data.iter().for_each(|(input, expected_result)| {
            assert_eq!(
                solver.solve_part_2(&input.to_string()),
                *expected_result.to_string(),
                "{}",
                input
            )
        });

        Ok(())
    }
}
