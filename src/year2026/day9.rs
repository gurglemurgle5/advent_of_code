use std::ops::Not;

use aoc_utils::prelude::*;

pub struct Day9;

impl Day for Day9 {
    fn part1(input: &str) -> usize {
        let mut grid: Grid<char> = input.parse().unwrap();

        derive_grid(&mut grid);

        calc_cost(&grid)
    }

    fn part2(input: &str) -> usize {
        let mut grid: Grid<char> = input.parse().unwrap();
        let full_cycle_len = grid.data().iter().filter(|char| **char != '#').count();

        derive_grid(&mut grid);

        'the_big_one: loop {
            let mut was_change_made = false;
            for y in 0..grid.height() {
                for x in 0..grid.width() {
                    if grid[(x, y)] != '.' {
                        continue;
                    }

                    let mut conn_edges = Edges::default();
                    let mut barrier_edges = Edges::default();

                    if y > 0 {
                        let above = grid[(x, y - 1)];
                        if Edges::conns_from_char(above).bottom {
                            conn_edges.top = true;
                        } else if Edges::barriers_from_char(above).bottom {
                            barrier_edges.top = true;
                        }
                    } else {
                        barrier_edges.top = true;
                    }
                    if x > 0 {
                        let left = grid[(x - 1, y)];
                        if Edges::conns_from_char(left).right {
                            conn_edges.left = true;
                        } else if Edges::barriers_from_char(left).right {
                            barrier_edges.left = true;
                        }
                    } else {
                        barrier_edges.left = true;
                    }
                    if y < grid.height() - 1 {
                        let below = grid[(x, y + 1)];
                        if Edges::conns_from_char(below).top {
                            conn_edges.bottom = true;
                        } else if Edges::barriers_from_char(below).top {
                            barrier_edges.bottom = true;
                        }
                    } else {
                        barrier_edges.bottom = true;
                    }
                    if x < grid.width() - 1 {
                        let right = grid[(x + 1, y)];
                        if Edges::conns_from_char(right).left {
                            conn_edges.right = true;
                        } else if Edges::barriers_from_char(right).left {
                            barrier_edges.right = true;
                        }
                    } else {
                        barrier_edges.right = true;
                    }

                    let mut possible_grid = None;

                    'possibilities: for possibility in
                        ['|', '-', 'F', '7', 'L', 'J'].into_iter().filter(|poss| {
                            let poss_edges = Edges::conns_from_char(*poss);
                            let mut is_valid = true;
                            if conn_edges.top && !poss_edges.top {
                                is_valid = false;
                            }
                            if conn_edges.left && !poss_edges.left {
                                is_valid = false;
                            }
                            if conn_edges.bottom && !poss_edges.bottom {
                                is_valid = false;
                            }
                            if conn_edges.right && !poss_edges.right {
                                is_valid = false;
                            }

                            if barrier_edges.top && poss_edges.top {
                                is_valid = false;
                            }
                            if barrier_edges.left && poss_edges.left {
                                is_valid = false;
                            }
                            if barrier_edges.bottom && poss_edges.bottom {
                                is_valid = false;
                            }
                            if barrier_edges.right && poss_edges.right {
                                is_valid = false;
                            }

                            is_valid
                        })
                    {
                        let mut new_grid = grid.clone();
                        new_grid[(x, y)] = possibility;
                        derive_grid(&mut new_grid);

                        let cycle_len = cycle_len(x, y, &new_grid);

                        if cycle_len == Some(full_cycle_len) {
                            grid = new_grid;
                            break 'the_big_one;
                        }

                        if cycle_len.is_none() {
                            if possible_grid.is_none() {
                                possible_grid = Some(new_grid);
                            } else {
                                possible_grid = None;
                                break 'possibilities;
                            }
                        }
                    }

                    if let Some(possible) = possible_grid {
                        grid = possible;
                        was_change_made = true;
                    }
                }
            }

            if !was_change_made {
                break;
            }
        }

        // for row in grid.rows() {
        //     println!(
        //         "{}",
        //         row.iter()
        //             .map(|char| match char {
        //                 '#' => '█',
        //                 '.' => '*',
        //                 '|' => '│',
        //                 '-' => '─',
        //                 'F' => '┌',
        //                 '7' => '┐',
        //                 'L' => '└',
        //                 'J' => '┘',
        //                 _ => *char,
        //             })
        //             .collect::<String>()
        //     );
        // }

        calc_cost(&grid)
    }
}

fn cycle_len(mut x: usize, mut y: usize, grid: &Grid<char>) -> Option<usize> {
    let mut previous = HashSet::new();
    previous.insert((x, y));

    let start_conns = Edges::conns_from_char(grid[(x, y)]);
    let mut dir = if start_conns.top {
        Dir::Up
    } else if start_conns.left {
        Dir::Left
    } else if start_conns.bottom {
        Dir::Down
    } else if start_conns.right {
        Dir::Right
    } else {
        panic!("gimme a path not an empty cell plz ):<");
    };

    loop {
        match dir {
            Dir::Up => y -= 1,
            Dir::Left => x -= 1,
            Dir::Down => y += 1,
            Dir::Right => x += 1,
        };
        if !previous.insert((x, y)) {
            return Some(previous.len());
        }
        let conns = Edges::conns_from_char(grid[(x, y)]);
        if conns.count() == 0 {
            return None;
        }

        if conns.top && dir != Dir::Down {
            dir = Dir::Up;
        } else if conns.left && dir != Dir::Right {
            dir = Dir::Left;
        } else if conns.bottom && dir != Dir::Up {
            dir = Dir::Down;
        } else if conns.right && dir != Dir::Left {
            dir = Dir::Right;
        } else {
            unreachable!();
        }
    }
}

#[derive(PartialEq, Eq)]
enum Dir {
    Up,
    Left,
    Down,
    Right,
}

fn derive_grid(grid: &mut Grid<char>) {
    loop {
        let mut was_change_made = false;
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                if grid[(x, y)] != '.' {
                    continue;
                }

                let mut conn_edges = Edges::default();
                let mut barrier_edges = Edges::default();

                if y > 0 {
                    let above = grid[(x, y - 1)];
                    if Edges::conns_from_char(above).bottom {
                        conn_edges.top = true;
                    } else if Edges::barriers_from_char(above).bottom {
                        barrier_edges.top = true;
                    }
                } else {
                    barrier_edges.top = true;
                }
                if x > 0 {
                    let left = grid[(x - 1, y)];
                    if Edges::conns_from_char(left).right {
                        conn_edges.left = true;
                    } else if Edges::barriers_from_char(left).right {
                        barrier_edges.left = true;
                    }
                } else {
                    barrier_edges.left = true;
                }
                if y < grid.height() - 1 {
                    let below = grid[(x, y + 1)];
                    if Edges::conns_from_char(below).top {
                        conn_edges.bottom = true;
                    } else if Edges::barriers_from_char(below).top {
                        barrier_edges.bottom = true;
                    }
                } else {
                    barrier_edges.bottom = true;
                }
                if x < grid.width() - 1 {
                    let right = grid[(x + 1, y)];
                    if Edges::conns_from_char(right).left {
                        conn_edges.right = true;
                    } else if Edges::barriers_from_char(right).left {
                        barrier_edges.right = true;
                    }
                } else {
                    barrier_edges.right = true;
                }

                if conn_edges.count() == 2 {
                    grid[(x, y)] = conn_edges.to_char();
                    was_change_made = true;
                } else if barrier_edges.count() == 2 {
                    grid[(x, y)] = (!barrier_edges).to_char();
                    was_change_made = true;
                }
            }
        }

        if !was_change_made {
            break;
        }
    }
}

fn calc_cost(grid: &Grid<char>) -> usize {
    grid.rows()
        .enumerate()
        .flat_map(|(row, data)| {
            data.iter().enumerate().map(move |(col, char)| {
                let base = match char {
                    '.' | '#' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => panic!("aaaaa"),
                };
                let position_factor = 1 + row + col * 1000;
                base * position_factor
            })
        })
        .sum()
}

#[derive(Clone, Copy, Default)]
struct Edges {
    top: bool,
    left: bool,
    bottom: bool,
    right: bool,
}

impl Edges {
    fn count(self) -> u8 {
        let mut count = 0;
        if self.top {
            count += 1;
        }
        if self.left {
            count += 1;
        }
        if self.bottom {
            count += 1;
        }
        if self.right {
            count += 1;
        }

        count
    }

    fn conns_from_char(char: char) -> Edges {
        match char {
            '#' | '.' => Edges::default(),
            '|' => Edges {
                top: true,
                left: false,
                bottom: true,
                right: false,
            },
            '-' => Edges {
                top: false,
                left: true,
                bottom: false,
                right: true,
            },
            'F' => Edges {
                top: false,
                left: false,
                bottom: true,
                right: true,
            },
            '7' => Edges {
                top: false,
                left: true,
                bottom: true,
                right: false,
            },
            'L' => Edges {
                top: true,
                left: false,
                bottom: false,
                right: true,
            },
            'J' => Edges {
                top: true,
                left: true,
                bottom: false,
                right: false,
            },
            _ => panic!(),
        }
    }

    fn to_char(self) -> char {
        assert_eq!(self.count(), 2);
        if self.top && self.bottom {
            '|'
        } else if self.left && self.right {
            '-'
        } else if self.bottom && self.right {
            'F'
        } else if self.bottom && self.left {
            '7'
        } else if self.top && self.right {
            'L'
        } else if self.top && self.left {
            'J'
        } else {
            unreachable!()
        }
    }

    fn barriers_from_char(char: char) -> Edges {
        match char {
            '.' => Edges::default(),
            _ => !Edges::conns_from_char(char),
        }
    }
}

impl Not for Edges {
    type Output = Edges;

    fn not(self) -> Self::Output {
        Edges {
            top: !self.top,
            left: !self.left,
            bottom: !self.bottom,
            right: !self.right,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day9::part1(
                "...#..
......
F...F.
L..7..
......
...#..
"
            ),
            290521
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day9::part2(
                "...#..
......
F...F.
L..7..
......
...#..
"
            ),
            662985
        );

        assert_eq!(
            Day9::part2(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
            ),
            2663193
        );
    }
}
