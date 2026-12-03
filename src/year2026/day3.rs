use aoc_utils::prelude::*;

pub struct Day3(String);

impl Day for Day3 {
    fn init(input: &str) -> Box<dyn Day>
    where
        Self: Sized,
    {
        Box::new(Self(input.into()))
    }

    fn part1(&self) -> String {
        let grid: Grid<char> = self.0.parse().unwrap();

        let mut total = 0;

        for y in 0..grid.height() {
            for x in 0..(grid.width() - 1) {
                if grid[(x, y)] == '.' {
                    continue;
                }
                for x2 in (x + 1)..grid.width() {
                    let length = x2 - x;
                    let y2 = y + length;
                    if y2 >= grid.height() {
                        continue;
                    }

                    if grid[(x, y)] == '#'
                        && grid[(x2, y)] == '#'
                        && grid[(x, y2)] == '#'
                        && grid[(x2, y2)] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }

        total.to_string()
    }

    fn part2(&self) -> String {
        let grid: Grid<char> = self.0.parse().unwrap();

        let mut total = 0;

        for y in 0..(grid.height() - 1) {
            for x in 0..(grid.width() - 1) {
                if grid[(x, y)] == '.' {
                    continue;
                }
                for x2 in (x + 1)..grid.width() {
                    for y2 in (y)..grid.height() {
                        let Some((x3, y3, x4, y4)) = calc(x, y, x2, y2) else {
                            continue;
                        };
                        if grid.get(x, y) == Some(&'#')
                            && grid.get(x2, y2) == Some(&'#')
                            && grid.get(x3, y3) == Some(&'#')
                            && grid.get(x4, y4) == Some(&'#')
                        {
                            total += 1;
                        }
                    }
                }
            }
        }

        total.to_string()
    }
}

fn calc(x1: usize, y1: usize, x2: usize, y2: usize) -> Option<(usize, usize, usize, usize)> {
    let x1 = x1 as i32;
    let y1 = y1 as i32;
    let x2 = x2 as i32;
    let y2 = y2 as i32;

    let x3 = x1 - (y2 - y1);
    let y3 = y1 + (x2 - x1);

    let x4 = x2 - (y2 - y1);
    let y4 = y2 + (x2 - x1);

    // dbg!((x1, y1, x2, y2, x3, y3, x4, y4));

    Some((
        x3.try_into().ok()?,
        y3.try_into().ok()?,
        x4.try_into().ok()?,
        y4.try_into().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day3::init(
                "#...#
.....
.....
.....
#...#
"
            )
            .part1(),
            "1"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day3::init(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            )
            .part2(),
            "6"
        );

        assert_eq!(
            Day3::init(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            )
            .part2(),
            "6"
        );

        assert_eq!(
            Day3::init(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )
            .part2(),
            "5"
        );
    }
}
