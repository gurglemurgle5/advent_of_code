use std::str::FromStr;

use aoc_utils::prelude::*;

pub struct Day5;

impl Day for Day5 {
    fn part1(input: &str) -> u32 {
        let buttons: Vec<Button> = input
            .trim()
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .split("] [")
            .map(|button| button.parse().unwrap())
            .collect();

        // key = num, val = required number of buttons to press to reach
        let mut nums = HashMap::new();
        nums.insert(0, 0);

        let max_buttons_pressed = 3;

        for i in 0..max_buttons_pressed {
            let mut new = Vec::new();
            for &num in nums.keys() {
                for button in &buttons {
                    let num = match button {
                        Button::Number(a) => num * 10 + a,
                        Button::Mul(a) => num * a,
                        Button::Div(a) => num / a,
                        Button::Replace(a, b) => num
                            .to_string()
                            .replace(&a.to_string(), &b.to_string())
                            .parse()
                            .unwrap(),
                        Button::Oct => {
                            let mut num = num;
                            let mut result = 0;
                            let mut i = 0;
                            while num > 0 {
                                result += (num & 0b111) * 10u32.pow(i);
                                num >>= 3;
                                i += 1;
                            }
                            result
                        }
                        Button::Bksp => num / 10,
                    };

                    if !nums.contains_key(&num) {
                        new.push((num, i + 1));
                    }
                }
            }
            nums.extend(new);
        }

        nums.keys().sum()
    }

    fn part2(input: &str) -> u32 {
        let buttons: Vec<Button> = input
            .trim()
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .split("] [")
            .map(|button| button.parse().unwrap())
            .collect();

        // key = num, val = required number of buttons to press to reach
        let mut nums = HashSet::new();
        nums.insert(0);

        let mut prev_nums = nums.clone();

        loop {
            let mut new = Vec::new();
            for &num in &nums {
                for button in &buttons {
                    let num = match button {
                        Button::Number(a) => num * 10 + a,
                        Button::Mul(a) => num * a,
                        Button::Div(a) => num / a,
                        Button::Replace(a, b) => num
                            .to_string()
                            .replace(&a.to_string(), &b.to_string())
                            .parse()
                            .unwrap(),
                        Button::Oct => {
                            let mut num = num;
                            let mut result = 0;
                            let mut i = 0;
                            while num > 0 {
                                result += (num & 0b111) * 10u32.pow(i);
                                num >>= 3;
                                i += 1;
                            }
                            result
                        }
                        Button::Bksp => num / 10,
                    };

                    if num < 10000 && !nums.contains(&num) {
                        new.push(num);
                    }
                }
            }
            nums.extend(new);

            if nums == prev_nums {
                break;
            }

            prev_nums = nums.clone();
        }

        nums.iter().sum()
    }
}

#[derive(Debug)]
enum Button {
    Number(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(s) = s.strip_prefix('*') {
            Ok(Button::Mul(s.parse().unwrap()))
        } else if let Some(s) = s.strip_prefix('/') {
            Ok(Button::Div(s.parse().unwrap()))
        } else if let Some((a, b)) = s.split_once("->") {
            Ok(Button::Replace(a.parse().unwrap(), b.parse().unwrap()))
        } else if s == "oct" {
            Ok(Button::Oct)
        } else if s == "bksp" {
            Ok(Button::Bksp)
        } else {
            Ok(Button::Number(s.parse().unwrap()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day5::part1(
                "[9] [*9] [/2] [1->9] [oct] [bksp]
"
            ),
            4268
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day5::part2(
                "[9] [*9] [/2] [1->9] [oct] [bksp]
"
            ),
            35332647
        );
    }
}
