use std::collections::HashMap;

use aoc_utils::prelude::*;

pub struct Day1;

impl Day for Day1 {
    type Output = u32;

    fn part1(input: &str) -> u32 {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in input.lines() {
            *counts.entry(line.parse().unwrap()).or_default() += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, val)| *val);
        counts.reverse();
        counts.into_iter().take(3).fold(1, |acc, elem| acc * elem.0)
    }

    fn part2(input: &str) -> u32 {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in input.lines() {
            *counts.entry(line.parse().unwrap()).or_default() += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, val)| *val);
        counts.into_iter().take(3).fold(1, |acc, elem| acc * elem.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day1::part1(
                "57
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
76
"
            ),
            186276
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day1::part2(
                "57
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
76
"
            ),
            193050
        );
    }
}
