use aoc_utils::Day;

// I am stealing
// https://www.reddit.com/r/adventofcode/comments/1pk87hl/2025_day_10_part_2_bifurcate_your_way_to_victory/
// because i do not like this problem and i don't wanna deal with it anymore

pub struct Day10(String);

impl Day for Day10 {
    fn init(input: &str) -> Box<dyn Day>
    where
        Self: Sized,
    {
        Box::new(Self(input.into()))
    }

    fn part1(&self) -> String {
        self.0
            .lines()
            .map(|line| {
                let mut parts = line.split(' ');
                let display = parts.next().unwrap();
                let _joltage = parts.next_back().unwrap();
                let buttons = parts;

                let display: Box<[bool]> = display
                    .chars()
                    .take(display.len() - 1)
                    .skip(1)
                    .map(|char| char == '#')
                    .collect();
                let buttons: Box<[Box<[usize]>]> = buttons
                    .map(|button| {
                        button[1..(button.len() - 1)]
                            .split(',')
                            .map(|light| light.parse().unwrap())
                            .collect()
                    })
                    .collect();

                (0..2i32.pow(buttons.len() as u32))
                    .filter_map(|i| {
                        let mut strat = vec![false; buttons.len()].into_boxed_slice();
                        for j in 0..strat.len() {
                            strat[j] = i & (1 << j) > 0;
                        }

                        let mut attempt = display.clone();
                        for (index, _) in strat.iter().enumerate().filter(|(_, bool)| **bool) {
                            for &light in &buttons[index] {
                                attempt[light] = !attempt[light];
                            }
                        }
                        if !attempt.contains(&true) {
                            Some(strat.iter().filter(|bool| **bool).count())
                        } else {
                            None
                        }
                    })
                    .min()
                    .unwrap()

                // to undo the display, we need to set all the lights to off (false)
                // this is the same as starting from all off and changing it to the display
            })
            .sum::<usize>()
            .to_string()
    }

    fn part2(&self) -> String {
        self.0
            .lines()
            .map(get_lowest_buttons_pushed_for_joltage)
            .sum::<u64>()
            .to_string()
    }
}

fn lowest_buttons_for_joltage(joltage: &[u8], buttons: &[Box<usize>]) -> Option<usize> {
    None
}

fn get_lowest_buttons_pushed_for_joltage(line: &str) -> u64 {
    let mut parts = line.split(' ');
    let _display = parts.next().unwrap();
    let joltage = parts.next_back().unwrap();

    let buttons: Box<[Box<[usize]>]> = parts
        .map(|button| {
            button[1..(button.len() - 1)]
                .split(',')
                .map(|light| light.parse().unwrap())
                .collect()
        })
        .collect();

    let buttons_inverse: Box<[Box<[usize]>]> = (0..joltage.len())
        .map(|i| {
            buttons
                .iter()
                .enumerate()
                .filter(|(_, indicies)| indicies.contains(&i))
                .map(|(i, _)| i)
                .collect()
        })
        .collect();

    let joltage: Box<[u8]> = joltage[1..(joltage.len() - 1)]
        .split(',')
        .map(|num| num.parse().unwrap())
        .collect();

    let buttons_max: Box<[u8]> = buttons
        .iter()
        .map(|button| button.iter().map(|index| joltage[*index]).min().unwrap())
        .collect();

    println!("max: {buttons_max:?}");

    let mut buttons_try = buttons_max.clone();
    buttons_try.fill(0);

    let mut lowest = None;

    'attempts: loop {
        let mut need_restart = false;
        for (&joltage, button_indicies) in joltage.iter().zip(buttons_inverse.iter()) {
            let mut attempted_joltage: u8 = button_indicies
                .iter()
                .map(|&index| buttons_try[index])
                .sum();

            if attempted_joltage > joltage {
                let mut did_the_thing = false;
                let mut prev_index = 0;

                for i in 0..button_indicies.len() {
                    let index = button_indicies[i];
                    let old = buttons_try[index];
                    buttons_try[prev_index..index].fill(0);
                    if attempted_joltage > joltage {
                        attempted_joltage -= old;
                        buttons_try[index] = 0;
                        prev_index = index + 1;
                    }
                    if attempted_joltage <= joltage {
                        let range = (index + 1)..buttons_try.len();
                        did_the_thing = !range.is_empty();
                        for index in range {
                            buttons_try[index] += 1;
                            if buttons_try[index] > buttons_max[index] {
                                buttons_try[index] = 0;
                                if index < buttons_try.len() - 1 {
                                    continue;
                                } else {
                                    break 'attempts;
                                }
                            } else {
                                break;
                            }
                        }
                        break;
                    }
                }
                if !did_the_thing {
                    break 'attempts;
                }

                // we need to recalc now
                attempted_joltage = button_indicies
                    .iter()
                    .map(|&index| buttons_try[index])
                    .sum();
            }
            if attempted_joltage < joltage {
                // let's try bumping up the leftmost button count to make it equal
                // also we need to set all numbers left of the one we incremented to zero so we don't skip them
                let mut prev_index = 0;
                for i in 0..button_indicies.len() {
                    let index_to_bump = button_indicies[i];
                    let old = buttons_try[index_to_bump];
                    buttons_try[prev_index..index_to_bump].fill(0);
                    buttons_try[index_to_bump] += joltage - attempted_joltage;
                    if buttons_try[index_to_bump] > buttons_max[index_to_bump] {
                        buttons_try[index_to_bump] = buttons_max[index_to_bump];
                        attempted_joltage += buttons_max[index_to_bump] - old;
                        prev_index = index_to_bump + 1;
                        continue;
                    }
                    break;
                }
                need_restart = true;
            }
        }

        if need_restart {
            continue;
        }

        println!("{buttons_try:?}");

        // above checks should have made sure joltage is valid
        let new: u64 = buttons_try.iter().map(|&num| num as u64).sum();
        if lowest.is_none_or(|lowest| new < lowest) {
            lowest = Some(new);
        }

        for index in 0..buttons_try.len() {
            buttons_try[index] += 1;
            if buttons_try[index] > buttons_max[index] {
                buttons_try[index] = 0;
                if index < buttons_try.len() - 1 {
                    continue;
                } else {
                    break 'attempts;
                }
            } else {
                break;
            }
        }
    }
    println!("{}", lowest.unwrap());
    lowest.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Day10::init(
                "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"
            )
            .part1(),
            "7"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day10::init(
                "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"
            )
            .part2(),
            "33"
        );
    }
}
