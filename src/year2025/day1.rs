use aoc_utils::Day;

pub struct Day1;

impl Day for Day1 {
    type Output = i32;

    fn part1(input: &str) -> i32 {
        let input = calc(input);
        let mut num: i32 = 50;
        let mut total = 0;

        for travel in &input {
            num += *travel as i32;
            num = num.rem_euclid(100);
            if num == 0 {
                total += 1;
            }
        }
        total
    }

    fn part2(input: &str) -> i32 {
        let input = calc(input);
        let mut num: i32 = 50;
        let mut total = 0;

        for &travel in &input {
            for _ in 0..(travel.abs()) {
                num += travel.signum() as i32;
                num = num.rem_euclid(100);
                if num == 0 {
                    total += 1;
                }
            }
        }
        total
    }
}

fn calc(input: &str) -> Box<[i16]> {
    input
        .lines()
        .map(|line| {
            (match line.chars().next().unwrap() {
                'L' => -1,
                'R' => 1,
                _ => panic!(),
            }) * line[1..].parse::<i16>().unwrap()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day1::part1("L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82"),
            3
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day1::part2("L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82"),
            6
        );
    }
}
