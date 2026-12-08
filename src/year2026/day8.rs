use aoc_utils::prelude::*;

pub struct Day8;

impl Day for Day8 {
    fn part1(input: &str) -> String {
        let mut lines = input.lines();
        let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
        let start: usize = lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap();
        let len: usize = lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap();

        let mut string = seed.to_owned();

        for n in 1.. {
            if string.len() >= start + len {
                break;
            }

            let reversed: String = string[(n - 1)..(n - 1 + n)].chars().rev().collect();
            string += &reversed;
        }

        string[(start - 1)..(start - 1 + len)].to_owned()
    }

    fn part2(input: &str) -> String {
        let mut lines = input.lines();
        let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
        let start: usize = lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap()
            + 100_000_000_000_000;
        let len: usize = lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap();

        let mut string = String::new();

        for i in (start - 1)..(start - 1 + len) {
            string.push(get_char_at_pos(i, seed));
        }

        string
    }
}

fn get_char_at_pos(pos: usize, str: &str) -> char {
    let len = str.len();
    if pos < len {
        return str.chars().nth(pos).unwrap();
    }
    let a = pos - len;
    let n = ((8 * a + 1).isqrt() - 1) / 2 + 1;

    let something = (n * (n + 1)) / 2 - 1;

    get_char_at_pos(something + n - a - 1, str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day8::part1(
                "Seed: abcde
Password start: 60
Password length: 8
"
            ),
            "dceacbed".to_owned()
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day8::part2(
                "Seed: abcde
Password start: 60
Password length: 8
"
            ),
            "edebcaac".to_owned()
        );
    }
}
