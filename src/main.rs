use std::env;
use std::error::Error;
use std::fs;
use std::process;

use minigrep::search;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err: &str| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let file_content = fs::read_to_string(&config.target_file)?;
    let lines = search(&config.query, &file_content);

    for line in &lines {
        println!("{line}");
    }

    Ok(())
}

struct Config {
    target_file: String,
    query: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }

        let target_file = &args[1];
        let query = &args[2];

        Ok(Config {
            target_file: target_file.clone(),
            query: query.clone(),
        })
    }
}
