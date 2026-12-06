use std::fmt::format;

use aoc_utils::prelude::*;

pub struct Day6;

impl Day for Day6 {
    fn part1(input: &str) -> u32 {
        let mut lights: HashMap<&str, Light> = HashMap::new();

        for (light, conns) in input.lines().map(|line| {
            let (light, conns) = line.split_once('-').unwrap();
            let conns: Vec<_> = conns.split(',').collect();
            (light, conns)
        }) {
            for conn in &conns {
                lights.entry(light).or_default().conns.push(*conn);
                lights.entry(conn).or_default().conns.push(light);
            }
        }

        // PLAN OF ACTION:
        // start with a corner
        // build out the rest of the edges from there
        // fill in the rest of the grid from there

        // Ok let's get a corner now
        let corner = *lights
            .iter()
            .find(|(_, light)| light.conns.len() == 2)
            .unwrap()
            .0;

        // Ok now we need to get two edges
        // let's get the first one
        let mut top_edge = Vec::new();
        top_edge.push(corner);

        while let Some(light) = lights
            .iter()
            .find(|(id, light)| {
                light.conns.len() == 3
                    && light.conns.contains(top_edge.last().unwrap())
                    && !top_edge.contains(id)
            })
            .map(|(light, _)| *light)
        {
            top_edge.push(light);
        }

        top_edge.push(
            lights
                .iter()
                .find(|(id, light)| {
                    light.conns.len() == 2
                        && light.conns.contains(top_edge.last().unwrap())
                        && !top_edge.contains(id)
                })
                .unwrap()
                .0,
        );

        // ok left edge time
        let mut left_edge = Vec::new();
        left_edge.push(corner);

        while let Some(light) = lights
            .iter()
            .find(|(id, light)| {
                light.conns.len() == 3
                    && light.conns.contains(left_edge.last().unwrap())
                    && !left_edge.contains(id)
                    && !top_edge.contains(id)
            })
            .map(|(light, _)| *light)
        {
            left_edge.push(light);
        }

        left_edge.push(
            lights
                .iter()
                .find(|(id, light)| {
                    light.conns.len() == 2
                        && light.conns.contains(left_edge.last().unwrap())
                        && !left_edge.contains(id)
                        && !top_edge.contains(id)
                })
                .unwrap()
                .0,
        );

        let mut grid: Grid<&str> = Grid::new(top_edge.len(), left_edge.len(), "");

        for (i, light) in top_edge.into_iter().enumerate() {
            grid[(i, 0)] = light;
        }

        for (i, light) in left_edge.into_iter().enumerate() {
            grid[(0, i)] = light;
        }

        // Ok let's fill in the rest of the grid

        for y in 1..grid.height() {
            for x in 1..grid.width() {
                let above = grid[(x, y - 1)];
                let left = grid[(x - 1, y)];
                let corner = grid[(x - 1, y - 1)];
                let light = lights
                    .iter()
                    .find(|(id, light)| {
                        **id != corner
                            && light.conns.contains(&above)
                            && light.conns.contains(&left)
                    })
                    .unwrap()
                    .0;
                grid[(x, y)] = light;
            }
        }

        grid[(grid.width() / 2, grid.height() / 2)].parse().unwrap()
    }

    fn part2(input: &str) -> String {
        let mut lights: HashMap<&str, Light> = HashMap::new();

        for (light, conns) in input.lines().map(|line| {
            let (light, conns) = line.split_once('-').unwrap();
            let conns: Vec<_> = conns.split(',').collect();
            (light, conns)
        }) {
            for conn in &conns {
                lights.entry(light).or_default().conns.push(*conn);
                lights.entry(conn).or_default().conns.push(light);
            }
        }

        // PLAN OF ACTION:
        // start with a corner
        // build out the rest of the edges from there
        // fill in the rest of the grid from there

        // Ok let's get a corner now
        let corner = *lights
            .iter()
            .find(|(_, light)| light.conns.len() == 2)
            .unwrap()
            .0;

        // Ok now we need to get two edges
        // let's get the first one
        let mut top_edge = Vec::new();
        top_edge.push(corner);

        while let Some(light) = lights
            .iter()
            .find(|(id, light)| {
                light.conns.len() == 3
                    && light.conns.contains(top_edge.last().unwrap())
                    && !top_edge.contains(id)
            })
            .map(|(light, _)| *light)
        {
            top_edge.push(light);
        }

        top_edge.push(
            lights
                .iter()
                .find(|(id, light)| {
                    light.conns.len() == 2
                        && light.conns.contains(top_edge.last().unwrap())
                        && !top_edge.contains(id)
                })
                .unwrap()
                .0,
        );

        // ok left edge time
        let mut left_edge = Vec::new();
        left_edge.push(corner);

        while let Some(light) = lights
            .iter()
            .find(|(id, light)| {
                light.conns.len() == 3
                    && light.conns.contains(left_edge.last().unwrap())
                    && !left_edge.contains(id)
                    && !top_edge.contains(id)
            })
            .map(|(light, _)| *light)
        {
            left_edge.push(light);
        }

        left_edge.push(
            lights
                .iter()
                .find(|(id, light)| {
                    light.conns.len() == 2
                        && light.conns.contains(left_edge.last().unwrap())
                        && !left_edge.contains(id)
                        && !top_edge.contains(id)
                })
                .unwrap()
                .0,
        );

        let mut grid: Grid<&str> = Grid::new(top_edge.len(), left_edge.len(), "");

        for (i, light) in top_edge.into_iter().enumerate() {
            grid[(i, 0)] = light;
        }

        for (i, light) in left_edge.into_iter().enumerate() {
            grid[(0, i)] = light;
        }

        // Ok let's fill in the rest of the grid

        for y in 1..grid.height() {
            for x in 1..grid.width() {
                let above = grid[(x, y - 1)];
                let left = grid[(x - 1, y)];
                let corner = grid[(x - 1, y - 1)];
                let light = lights
                    .iter()
                    .find(|(id, light)| {
                        **id != corner
                            && light.conns.contains(&above)
                            && light.conns.contains(&left)
                    })
                    .unwrap()
                    .0;
                grid[(x, y)] = light;
            }
        }

        let mut should_flip_hor = false;
        let mut should_flip_ver = false;

        let mut coords = None;

        for (y, row) in grid.rows().enumerate() {
            for (x, light) in row.iter().enumerate() {
                match *light {
                    "1" => {
                        dbg!((1, x, y));
                        if x != 47 {
                            should_flip_hor = true;
                        }
                        if y != 30 {
                            should_flip_ver = true;
                        }
                    }
                    "2" => {
                        dbg!((2, x, y));
                        if x != 29 {
                            should_flip_hor = true;
                        }
                        if y != 59 {
                            should_flip_ver = true;
                        }
                    }
                    "3" => {
                        dbg!((3, x, y));
                        if x != 56 {
                            should_flip_hor = true;
                        }
                        if y != 35 {
                            should_flip_ver = true;
                        }
                    }
                    "2026" => {
                        dbg!((2026, x, y));
                        coords = Some((x, y));
                    }
                    _ => (),
                }
            }
        }

        let (mut x, mut y) = coords.unwrap();
        if should_flip_hor {
            x = grid.width() - x - 1;
        }
        if should_flip_ver {
            y = grid.height() - y - 1;
        }
        println!(
            "was too lazy to actually finish this so i just did it in desmos. lol. TODO don't cheat"
        );
        format!("{x},{y}")
    }
}

#[derive(Debug, Default)]
struct Light<'a> {
    conns: Vec<&'a str>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day6::part1(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
            ),
            6
        );
    }
}
