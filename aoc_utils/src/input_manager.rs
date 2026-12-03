//! Get aoc input

use reqwest::blocking::Client;
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

/// Manages retriving AOC inputs
pub struct InputManager {
    client: Client,
    token: Option<String>,
}

impl InputManager {
    // TODO: this should have a better name that more clearly implies that data is read from
    // the filesystem
    #[expect(clippy::new_without_default)]
    pub fn new() -> InputManager {
        let _ = fs::create_dir_all(cache_dir());
        let client = reqwest::blocking::Client::builder().build().unwrap();

        let token = fs::read_to_string(token_path()).ok();

        InputManager { client, token }
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub fn set_token(&mut self, token: String) {
        let _ = Self::write_token_to_file(&token);
        self.token = Some(token);
    }

    fn write_token_to_file(token: &str) -> io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(token_path())?;

        file.write_all(token.as_bytes())
    }

    pub fn get_input(&self, year: u16, day: u8) -> String {
        let token = self.token.as_ref().expect("token not yet set!");

        let mut path = cache_dir();
        path.extend([year.to_string(), day.to_string()]);
        path.add_extension("txt");

        if let Ok(input) = fs::read_to_string(&path) {
            input
        } else {
            let response = self
                .client
                .get(format!("https://adventofcode.com/{year}/day/{day}/input"))
                .header("Cookie", format!("session={}", token))
                .send()
                .unwrap()
                .error_for_status()
                .unwrap();

            let input = response.text().unwrap();

            let mut options = fs::OpenOptions::new();

            let _ = fs::create_dir_all(path.parent().expect("no parent path???"));
            let mut file = options
                .create_new(true)
                .write(true)
                .open(path)
                .expect("could not create input file");
            file.write_all(input.as_bytes())
                .expect("could not write input to file");
            input
        }
    }

    pub fn get_input_path(&self, year: u16, day: u8) -> PathBuf {
        let mut path = cache_dir();
        path.extend([year.to_string(), day.to_string()]);
        path.add_extension("txt");
        path
    }
}

fn cache_dir() -> PathBuf {
    let mut dir = if let Some(dir) = env::var_os("XDG_CACHE_HOME") {
        dir.into()
    } else {
        let mut home = env::home_dir().expect("Could not get home directory");
        home.push(".cache");
        home
    };
    dir.push("gurgle_advent_of_code");
    dir
}

fn token_path() -> PathBuf {
    let mut path = cache_dir();
    path.push("token.txt");
    path
}
