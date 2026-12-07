// roygbv; Starting at a red waypoint, what distance would the program cause the robot to travel?

use std::fs;

fn accum_distance(program: &String) -> usize
{
    let pattern = "roygbv";
    let pattern_len = pattern.len();

    let mut current_char = 'r';

    let mut distance = 0;

    for char in program.chars() {
        let current_index = pattern.find(current_char).unwrap();
        let next_index = pattern.find(char).unwrap();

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
fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();

    let distance = accum_distance(&input);
    println!("Accumulate distance: {}", distance);
}