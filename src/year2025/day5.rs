use std::ops::RangeInclusive;

use aoc_utils::{Day, range_reduce};

pub struct Day5;

impl Day for Day5 {
    type Output = u64;

    fn part1(input: &str) -> u64 {
        let (ranges, ids) = input.split_once("\n\n").unwrap();
        let ranges: Vec<RangeInclusive<u64>> = ranges
            .lines()
            .map(|line| {
                let (start, end) = line.split_once('-').unwrap();
                (start.parse().unwrap())..=(end.parse().unwrap())
            })
            .collect();
        let ids: Vec<u64> = ids.lines().map(|line| line.parse().unwrap()).collect();
        let safe = ids
            .iter()
            .filter(|id| ranges.iter().any(|range| range.contains(id)))
            .count();
        safe as u64
    }

    fn part2(input: &str) -> u64 {
        let (ranges, _) = input.split_once("\n\n").unwrap();
        let ranges: Vec<RangeInclusive<u64>> = ranges
            .lines()
            .map(|line| {
                let (start, end) = line.split_once('-').unwrap();
                (start.parse().unwrap())..=(end.parse().unwrap())
            })
            .collect();

        let ranges = range_reduce(&ranges);
        ranges
            .into_iter()
            .map(|range| range.end() - range.start() + 1)
            .sum::<u64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day5::part1(
                "3-5
10-14
16-20
12-18

1
5
8
11
17
32
"
            ),
            3
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day5::part2(
                "3-5
10-14
16-20
12-18

1
5
8
11
17
32
"
            ),
            14
        );
    }
}
