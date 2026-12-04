use aoc_utils::prelude::*;

pub struct Day4;

impl Day for Day4 {
    fn part1(input: &str) -> usize {
        input.lines().map(calc).sum()
    }

    fn part2(input: &str) -> usize {
        let str: String = input.lines().flat_map(|line| line.chars()).collect();
        calc(&str)
    }
}

fn calc(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    'sizes: for i in 1..chars.len() {
        let mut instructions = vec![None; i];
        for chunk in chars.chunks(i) {
            for (i, char) in chunk.iter().enumerate() {
                if *char == '?' {
                    continue;
                }
                if instructions[i].is_none_or(|inst| inst == *char) {
                    instructions[i] = Some(*char);
                } else {
                    continue 'sizes;
                }
            }
        }
        return i;
    }
    chars.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day4::part1(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
            ),
            16
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day4::part2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
            ),
            16
        );
    }
}
