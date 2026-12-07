// Analyze your map of all the trees in the area. How many squares does the map contain?

use std::fs;

fn find_squares(rows: &[&str]) -> usize {
    let mut num_squares = 0;
    let mut tree_locations: Vec<(usize, usize)> = Vec::new();

    let mut current_row_idx = 0;
    for row in rows {
        for char_idx in row.char_indices() {
            if char_idx.1 == '#' {

                // search prev locs for rest of square
                for loc in &tree_locations {
                    if loc.0 >= char_idx.0 || loc.1 >= current_row_idx {
                        continue;
                    }

                    if char_idx.0 - loc.0 == current_row_idx - loc.1 {
                        if tree_locations.contains(&(loc.0, current_row_idx)) &&
                           tree_locations.contains(&(char_idx.0, loc.1)) {
                            num_squares += 1;
                        }
                    }
                }

                tree_locations.push((char_idx.0, current_row_idx));
            }
        }
        current_row_idx += 1;
    }

    return num_squares;
}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").unwrap();
    let rows: Vec<&str> = input
        .lines()
        .collect();

    println!("Num squares: {}", find_squares(&rows));
}

#[cfg(test)]
mod part1_tests {
    use crate::find_squares;

    #[test]
    fn easy_corners() {
        let sample = [
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ];
        assert_eq!(find_squares(&sample), 1);
    }

    #[test]
    fn one_square_mess() {
        let sample = [
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ];
        assert_eq!(find_squares(&sample), 1);
    }

    #[test]
    fn simple_two_square() {
        let sample = [
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ];
        assert_eq!(find_squares(&sample), 2);
    }
}