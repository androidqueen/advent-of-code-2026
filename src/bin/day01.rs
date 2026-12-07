// Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?

use std::fs;

use advent_of_code_2026::get_highest_counts;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();

    let numbers: Vec<i32> = input
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let sorted_counts = get_highest_counts(&numbers);
    let last3 = &sorted_counts[sorted_counts.len() - 3..];

    println!("Top 3 IDs are: {:?} {:?} {:?}", last3[0], last3[1], last3[2]);
    println!("{}", last3[0].1 * last3[1].1 * last3[2].1);

    let least_common = &sorted_counts[0..3];
    println!("Least common IDs are: {:?}", least_common);
    println!("Multiplied together: {}", least_common[0].1 * least_common[1].1 * least_common[2].1);
}