use aoc_utils::prelude::*;

pub struct Day1;

impl Day for Day1 {
    type Output = i32;

    fn part1(input: &str) -> Self::Output {
        let mut total = 0;
        for char in input.chars() {
            if char == '(' {
                total += 1;
            } else {
                total -= 1;
            }
        }
        total.into()
    }

    fn part2(input: &str) -> Self::Output {
        let mut total = 0;
        for (i, char) in input.chars().enumerate() {
            if char == '(' {
                total += 1;
            } else {
                total -= 1;
            }
            if total < 0 {
                return (i + 1) as i32;
            }
        }
        panic!("input did not go into basement");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(Day1::part1("(())"), 0);
        assert_eq!(Day1::part1("()()"), 0);
    }

    #[test]
    fn test_three() {
        assert_eq!(Day1::part1("((("), 3);
        assert_eq!(Day1::part1("(()(()("), 3);
        assert_eq!(Day1::part1("))((((("), 3);
    }

    #[test]
    fn test_negative_one() {
        assert_eq!(Day1::part1("())"), -1);
        assert_eq!(Day1::part1("))("), -1);
    }

    #[test]
    fn test_negative_three() {
        assert_eq!(Day1::part1(")))"), -3);
        assert_eq!(Day1::part1(")())())"), -3);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Day1::part2(")"), 1);
        assert_eq!(Day1::part2("()())"), 5);
    }
}
