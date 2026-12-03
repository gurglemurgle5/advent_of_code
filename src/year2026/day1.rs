use std::collections::HashMap;

use aoc_utils::prelude::*;

pub struct Day1(String);

impl Day for Day1 {
    fn init(input: &str) -> Box<dyn Day>
    where
        Self: Sized,
    {
        Box::new(Day1(input.to_owned()))
    }

    fn part1(&self) -> String {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in self.0.lines() {
            *counts.entry(line.parse().unwrap()).or_default() += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, val)| *val);
        counts.reverse();
        counts
            .into_iter()
            .take(3)
            .fold(1, |acc, elem| acc * elem.0)
            .to_string()
    }

    fn part2(&self) -> String {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in self.0.lines() {
            *counts.entry(line.parse().unwrap()).or_default() += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, val)| *val);
        counts
            .into_iter()
            .take(3)
            .fold(1, |acc, elem| acc * elem.0)
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day1::init(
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
            )
            .part1(),
            "186276"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day1::init(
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
            )
            .part2(),
            "193050"
        );
    }
}
