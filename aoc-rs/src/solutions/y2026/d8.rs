use crate::Solution;

pub struct D8 {}

fn algo_step(s: String, step: usize) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    for i in (step - 1..step - 1 + step).rev() {
        chars.push(chars[i]);
    }

    return chars.iter().cloned().collect::<String>();
}

impl Solution for D8 {
    fn solve_part_1(&self, input: &String) -> String {
        let lines: Vec<&str> = input.lines().collect();
        let seed = lines[0].strip_prefix("Seed: ").unwrap();
        let start = lines[1]
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let length = lines[2]
            .strip_prefix("Password length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let mut candidate = seed.to_string();
        let mut n = 1;
        while candidate.len() < start + length {
            candidate = algo_step(candidate, n);
            n += 1
        }

        return candidate[start - 1..start + length - 1].to_string();
    }

    fn solve_part_2(&self, input: &String) -> String {
        // this is going to be some sort of "find how the pattern repeats thing"
        let lines: Vec<&str> = input.lines().collect();
        let seed = lines[0].strip_prefix("Seed: ").unwrap();
        let start = lines[1]
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        // + 100000000000000; // brute forcing won't work (quickly (enough))

        let length = lines[2]
            .strip_prefix("Password length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let mut candidate = seed.to_string();
        let mut n = 1;
        while candidate.len() < start + length {
            candidate = algo_step(candidate, n);
            n += 1
        }

        return candidate[start - 1..start + length - 1].to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 8)?;

        let solver = D8 {};

        assert_eq!(solver.solve_part_1(&input), "dceacbed");
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), Box<dyn std::error::Error>> {
        let input = crate::read_test_input(2026, 8)?;

        let solver = D8 {};

        assert_eq!(solver.solve_part_2(&input), "edebcaac");
        Ok(())
    }
}
