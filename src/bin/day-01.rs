use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day-01.txt");

fn get_elem_freqs(input: &str) -> Vec<(usize, usize)> {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for line in input.lines() {
        let elem = line.parse().expect("Expected an integer");
        *counts.entry(elem).or_default() += 1;
    }

    let mut freqs: Vec<_> = counts.into_iter().collect();

    freqs.sort_by_key(|(_, count)| *count);

    freqs
}

fn part_one(freqs: &[(usize, usize)]) -> usize {
    freqs.iter().rev().take(3).map(|&(elem, _)| elem).product()
}

fn part_two(freqs: &[(usize, usize)]) -> usize {
    freqs.iter().take(3).map(|&(elem, _)| elem).product()
}

fn main() {
    let freqs = get_elem_freqs(INPUT);
    println!("Part 1: {}", part_one(&freqs));
    println!("Part 2: {}", part_two(&freqs));
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_one() {
        let freqs = get_elem_freqs(SAMPLE_INPUT);
        assert_eq!(part_one(&freqs), 186276)
    }

    #[test]
    fn test_part_two() {
        let freqs = get_elem_freqs(SAMPLE_INPUT);
        assert_eq!(part_two(&freqs), 193050)
    }
}
