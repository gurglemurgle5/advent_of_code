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

        for y in 0..(grid.height() - 1) {
            for x in 0..(grid.width() - 1) {
                if grid[(x, y)] == '.' {
                    continue;
                }
                for x2 in (x + 1)..grid.width() {
                    let y2 = y + x2 - x;
                    if y2 >= grid.height() {
                        continue;
                    }

                    if grid[(x2, y)] == '#' && grid[(x, y2)] == '#' && grid[(x2, y2)] == '#' {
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
                for y2 in (y)..(grid.height().min(y + x + 1)) {
                    let dy = y2 - y;
                    for x2 in (x + 1)..(grid.width().min(grid.height() + x - y2)) {
                        if grid[(x2, y2)] == '.' {
                            continue;
                        }
                        let dx = x2 - x;

                        let x3 = x - dy;
                        let y3 = y + dx;
                        let x4 = x2 - dy;
                        let y4 = y2 + dx;

                        if grid[(x3, y3)] == '#' && grid[(x4, y4)] == '#' {
                            total += 1;
                        }
                    }
                }
            }
        }

        total.to_string()
    }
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
