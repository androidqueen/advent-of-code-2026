// roygbv; Starting at a red waypoint, what distance would the program cause the robot to travel?

use std::fs;

const PATTERN: &str = "roygbv";

fn accum_distance(program: &String) -> usize
{
    let pattern_len = PATTERN.len();

    let mut current_char = 'r';

    let mut distance = 0;

    for char in program.chars() {
        let current_index = PATTERN.find(current_char).unwrap();
        let next_index = PATTERN.find(char).unwrap();

        if next_index > current_index {
            distance += next_index - current_index;
        }
        else {
            distance += pattern_len - current_index;
            distance += next_index;
        }

        current_char = char;
    }

    return distance;
}

fn rearrange_path(program: &String) -> String
{
    let mut chars: Vec<char> = program.chars().collect();
    fn longer_distance(a: &char, b: &char) -> std::cmp::Ordering {
        return accum_distance(&format!("{b}{a}")).cmp(&accum_distance(&format!("{a}{b}")));
    }

    chars.sort_unstable_by(|a, b| longer_distance(a, b));
    let sorted: String = chars.into_iter().collect();
    println!("{}", sorted);
    return sorted;
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();

    let distance = accum_distance(&input);
    println!("Accumulate distance: {}", distance);

    let longest_distance = accum_distance(&rearrange_path(&input));
    println!("Longest distance: {}", longest_distance);
}

#[cfg(test)]
mod part1_tests {
    use super::*;

    #[test]
    fn roygbv() {
        assert_eq!(accum_distance(&"roygbv".to_string()), 11);
    }

    #[test]
    fn vbgyor() {
        assert_eq!(accum_distance(&"vbgyor".to_string()), 30);
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(accum_distance(&"vvvvvv".to_string()), 35);
    }
}

#[cfg(test)]
mod part2_tests {
    use super::*;

    #[test]
    fn vrvbvg() {
        assert_eq!(accum_distance(&rearrange_path(&"vrvbvg".to_string())), 33);
    }

    #[test]
    fn groovyyoyo() {
        assert_eq!(accum_distance(&rearrange_path(&"groovyyoyo".to_string())), 55);
    }

    #[test]
    fn roygbvroygbvroygbv() {
        assert_eq!(accum_distance(&rearrange_path(&"roygbvroygbvroygbv".to_string())), 103);
    }
}