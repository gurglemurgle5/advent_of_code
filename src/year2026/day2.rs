use std::iter::repeat_n;

use aoc_utils::predude::*;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const WAYPOINTS_REVERSE: [char; 6] = {
    let mut waypoints = WAYPOINTS;
    waypoints.reverse();
    waypoints.rotate_right(1);
    waypoints
};

pub struct Day2(String);

impl Day for Day2 {
    fn init(input: &str) -> Box<dyn Day>
    where
        Self: Sized,
    {
        Box::new(Day2(input.to_owned()))
    }

    fn part1(&self) -> String {
        let mut dist = 0;

        for dest in self.0.trim().chars() {
            loop {
                dist += 1;
                let current = WAYPOINTS[dist % WAYPOINTS.len()];
                if current == dest {
                    break;
                }
            }
        }
        dist.to_string()
    }

    fn part2(&self) -> String {
        let mut counts: HashMap<char, usize> = HashMap::new();

        for char in self.0.trim().chars() {
            *counts.entry(char).or_default() += 1;
        }

        let input: String = WAYPOINTS_REVERSE
            .iter()
            .flat_map(|waypoint| {
                repeat_n(waypoint, counts.get(waypoint).copied().unwrap_or_default())
            })
            .collect();

        let mut dist = 0;

        for dest in input.trim().chars() {
            loop {
                dist += 1;
                let current = WAYPOINTS[dist % WAYPOINTS.len()];
                if current == dest {
                    break;
                }
            }
        }
        dist.to_string()
    }
}
