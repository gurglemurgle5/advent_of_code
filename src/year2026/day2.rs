use std::iter::repeat_n;

use aoc_utils::predude::*;

pub struct Day2(String);

impl Day for Day2 {
    fn init(input: &str) -> Box<dyn Day>
    where
        Self: Sized,
    {
        Box::new(Day2(input.to_owned()))
    }

    fn part1(&self) -> String {
        let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

        let mut dist = 0;

        for dest in self.0.trim().chars() {
            loop {
                dist += 1;
                let current = waypoints[dist % waypoints.len()];
                if current == dest {
                    break;
                }
            }
        }
        dist.to_string()
    }

    fn part2(&self) -> String {
        let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

        let mut counts: HashMap<char, usize> = HashMap::new();

        for char in self.0.trim().chars() {
            *counts.entry(char).or_default() += 1;
        }

        let input: String = repeat_n('r', counts[&'r'])
            .chain(repeat_n('v', counts.get(&'v').copied().unwrap_or_default()))
            .chain(repeat_n('b', counts.get(&'b').copied().unwrap_or_default()))
            .chain(repeat_n('g', counts.get(&'g').copied().unwrap_or_default()))
            .chain(repeat_n('y', counts.get(&'y').copied().unwrap_or_default()))
            .chain(repeat_n('o', counts.get(&'o').copied().unwrap_or_default()))
            .collect();

        let mut dist = 0;

        for dest in input.trim().chars() {
            loop {
                dist += 1;
                let current = waypoints[dist % waypoints.len()];
                if current == dest {
                    break;
                }
            }
        }
        dist.to_string()
    }
}
