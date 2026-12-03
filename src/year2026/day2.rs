use std::iter::repeat_n;

use aoc_utils::prelude::*;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const WAYPOINTS_REVERSE: [char; 6] = {
    let mut waypoints = WAYPOINTS;
    waypoints.reverse();
    waypoints.rotate_right(1);
    waypoints
};

pub struct Day2;

impl Day for Day2 {
    type Output = usize;

    fn part1(input: &str) -> usize {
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
        dist
    }

    fn part2(input: &str) -> usize {
        let mut counts: HashMap<char, usize> = HashMap::new();

        for char in input.trim().chars() {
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
        dist
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(Day2::part1("obbvb"), 16);
        assert_eq!(Day2::part1("roygbv"), 11);
        assert_eq!(Day2::part1("vbgyor"), 30);
        assert_eq!(Day2::part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day2::part2("rybryb"), 32);
        assert_eq!(Day2::part2("vrvbvg"), 33);
        assert_eq!(Day2::part2("groovyyoyo"), 55);
        assert_eq!(Day2::part2("roygbvroygbvroygbv"), 103);
    }
}
