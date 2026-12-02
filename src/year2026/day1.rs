use std::collections::HashMap;

use aoc_utils::predude::*;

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
        format!(
            "{}",
            counts
                .iter()
                .copied()
                .take(3)
                .fold(1, |acc, elem| acc * elem.0)
        )
    }

    fn part2(&self) -> String {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in self.0.lines() {
            *counts.entry(line.parse().unwrap()).or_default() += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, val)| *val);
        format!(
            "{}",
            counts
                .iter()
                .copied()
                .take(3)
                .fold(1, |acc, elem| acc * elem.0)
        )
    }
}
