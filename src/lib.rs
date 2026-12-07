use std::collections::HashMap;

pub fn get_highest_counts(numbers: &[i32]) -> Vec<(usize, i32)> {
    // iterate over all numbers, keep counts, track highest 3 counts

    let mut counts: HashMap<i32, usize> = HashMap::new();
    let mut highest_counts: Vec<(usize, i32)> = Vec::new();

    for number in numbers {
        let count = counts.entry(*number).or_insert(0);
        *count += 1;

        // check new count against highest counts
        let mut found: bool = false;
        for (high_count, id) in highest_counts.iter_mut() {

            // update count if it's already a high count
            if *id == *number {
                *high_count = *count;
                found = true;
                break;
            }
        }
        
        if !found {
            // TODO: only keep IDs with 3 highest counts
            highest_counts.push((*count, *number));
        }

        // sort by increasing so we can always check against the first
        highest_counts.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    }

    return highest_counts;
}