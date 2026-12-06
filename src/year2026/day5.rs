use std::{mem::take, str::FromStr};

use aoc_utils::prelude::*;

pub struct Day5;

impl Day for Day5 {
    fn part1(input: &str) -> u32 {
        let buttons: Vec<Button> = input
            .trim()
            .split(" ")
            .map(|button| button.parse().unwrap())
            .collect();

        let mut nums = HashSet::new();
        let mut nums_to_process = Vec::new();
        nums_to_process.push(0);

        for _ in 0..3 {
            for num in take(&mut nums_to_process) {
                for button in &buttons {
                    let num = button.press(num);

                    if nums.insert(num) {
                        nums_to_process.push(num);
                    }
                }
            }
        }

        nums.iter().sum()
    }

    fn part2(input: &str) -> u32 {
        let buttons: Vec<Button> = input
            .trim()
            .split(" ")
            .map(|button| button.parse().unwrap())
            .collect();

        let mut nums = HashSet::new();
        let mut nums_to_process = Vec::new();
        nums_to_process.push(0);

        while !nums_to_process.is_empty() {
            for num in take(&mut nums_to_process) {
                for button in &buttons {
                    let num = button.press(num);

                    if num < 10000 && nums.insert(num) {
                        nums_to_process.push(num);
                    }
                }
            }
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

impl Button {
    fn press(&self, num: u32) -> u32 {
        match self {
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
        }
    }
}

impl FromStr for Button {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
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
