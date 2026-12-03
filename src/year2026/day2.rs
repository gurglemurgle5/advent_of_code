use std::iter::repeat_n;

use aoc_utils::prelude::*;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(Day2::init("obbvb").part1(), "16");
        assert_eq!(Day2::init("roygbv").part1(), "11");
        assert_eq!(Day2::init("vbgyor").part1(), "30");
        assert_eq!(Day2::init("vvvvvv").part1(), "35");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day2::init("rybryb").part2(), "32");
        assert_eq!(Day2::init("vrvbvg").part2(), "33");
        assert_eq!(Day2::init("groovyyoyo").part2(), "55");
        assert_eq!(Day2::init("roygbvroygbvroygbv").part2(), "103");
    }
}
