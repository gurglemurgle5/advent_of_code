use std::str::FromStr;

use aoc_utils::Day;

pub struct Day2;

impl Day for Day2 {
    type Output = i32;

    fn part1(input: &str) -> i32 {
        let presents: Vec<Present> = input.lines().map(|line| line.parse().unwrap()).collect();

        let total = presents
            .iter()
            .map(|present| present.surface_area_plus_slack())
            .sum();

        total
    }

    fn part2(input: &str) -> i32 {
        let presents: Vec<Present> = input.lines().map(|line| line.parse().unwrap()).collect();

        let total = presents.iter().map(|present| present.ribbon()).sum();

        total
    }
}

struct Present {
    l: i32,
    w: i32,
    h: i32,
}

impl Present {
    fn surface_area_plus_slack(&self) -> i32 {
        let lw = self.l * self.w;
        let wh = self.w * self.h;
        let hl = self.h * self.l;
        lw * 2 + wh * 2 + hl * 2 + lw.min(wh).min(hl)
    }

    fn volume(&self) -> i32 {
        self.l * self.w * self.h
    }

    fn ribbon(&self) -> i32 {
        let lw = (self.l + self.w) * 2;
        let wh = (self.w + self.h) * 2;
        let hl = (self.h + self.l) * 2;
        lw.min(wh).min(hl) + self.volume()
    }
}

impl FromStr for Present {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let dims: Vec<i32> = s.split('x').map(|num| num.parse().unwrap()).collect();
        Ok(Present {
            l: dims[0],
            w: dims[1],
            h: dims[2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2x3x4() {
        assert_eq!(Day2::part1("2x3x4"), 58);
        assert_eq!(Day2::part2("2x3x4"), 34);
    }

    #[test]
    fn test_1x1x10() {
        assert_eq!(Day2::part1("1x1x10"), 43);
        assert_eq!(Day2::part2("1x1x10"), 14);
    }
}
