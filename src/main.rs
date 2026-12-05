use std::{
    hint::black_box,
    process::ExitCode,
    time::{Duration, Instant},
};

use advent_of_code::get_day;
use aoc_utils::input_manager::InputManager;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command()]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run {
        year: u16,
        day: u8,
    },
    SetToken {
        token: String,
    },
    GetInput {
        year: u16,
        day: u8,
    },
    GetInputPath {
        year: u16,
        day: u8,
    },
    Bench {
        year: u16,
        day: u8,
        #[arg(short, long, default_value = "10")]
        runs: u32,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut input_manager = InputManager::new();
    match cli.command {
        Commands::Run { year, day } => {
            if let Some(day_handle) = get_day(year, day) {
                let input = input_manager.get_input(year, day);
                println!("Part 1: {}", day_handle.part1(&input));
                println!("Part 2: {}", day_handle.part2(&input));
            } else {
                eprintln!("Day specified not implemented!");
                return ExitCode::FAILURE;
            }
        }
        Commands::SetToken { token } => input_manager.set_token(token),
        Commands::GetInput { year, day } => {
            if input_manager.token().is_none() {
                eprintln!("ERROR: No token set!");
                return ExitCode::FAILURE;
            }
            let input = input_manager.get_input(year, day);
            print!("{input}");
        }
        Commands::GetInputPath { year, day } => {
            // TODO: download input if it hasn't been downloaded yet
            let input_path = input_manager.get_input_path(year, day);
            println!("{}", input_path.display());
        }
        Commands::Bench { year, day, runs } => {
            if let Some(day_handle) = get_day(year, day) {
                let input = input_manager.get_input(year, day);

                let part1_average = bench(|input| day_handle.part1(input), &input, runs);
                println!("Part 1 - Average duration: {part1_average:?}");

                let part2_average = bench(|input| day_handle.part2(input), &input, runs);
                println!("Part 2 - Average duration: {part2_average:?}");

                println!("Total average: {:?}", part1_average + part2_average);
            } else {
                eprintln!("Day specified not implemented!");
                return ExitCode::FAILURE;
            }
        }
    }

    ExitCode::SUCCESS
}

fn bench<T: Fn(&str) -> U, U>(fun: T, input: &str, runs: u32) -> Duration {
    let now = Instant::now();
    for _ in 0..runs {
        black_box(fun(black_box(input)));
    }
    let duration = now.elapsed();

    duration / runs
}
