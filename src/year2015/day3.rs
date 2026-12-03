use std::collections::HashSet;

use aoc_utils::Day;

pub struct Day3;

impl Day for Day3 {
    type Output = usize;

    fn part1(input: &str) -> Self::Output {
        let mut visited = HashSet::new();

        let mut x = 0;
        let mut y = 0;

        visited.insert((x, y));

        for char in input.chars() {
            match char {
                '^' => y += 1,
                'v' => y -= 1,
                '>' => x += 1,
                '<' => x -= 1,
                _ => panic!(),
            }
            visited.insert((x, y));
        }

        visited.len()
    }

    fn part2(input: &str) -> Self::Output {
        let mut visited = HashSet::new();

        let mut x1 = 0;
        let mut y1 = 0;
        let mut x2 = 0;
        let mut y2 = 0;

        visited.insert((0, 0));

        for (i, char) in input.chars().enumerate() {
            if i % 2 == 0 {
                match char {
                    '^' => y1 += 1,
                    'v' => y1 -= 1,
                    '>' => x1 += 1,
                    '<' => x1 -= 1,
                    _ => panic!(),
                }
                visited.insert((x1, y1));
            } else {
                match char {
                    '^' => y2 += 1,
                    'v' => y2 -= 1,
                    '>' => x2 += 1,
                    '<' => x2 -= 1,
                    _ => panic!(),
                }
                visited.insert((x2, y2));
            }
        }

        visited.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(Day3::part1(">"), 2);
        assert_eq!(Day3::part1("^>v<"), 4);
        assert_eq!(Day3::part1("^v^v^v^v^v"), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day3::part2("^v"), 3);
        assert_eq!(Day3::part2("^>v<"), 3);
        assert_eq!(Day3::part2("^v^v^v^v^v"), 11);
    }
}
