use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = parse_config(&args);

    let file_content = fs::read_to_string(&config.target_file)
        .expect("Target file should be readable.");

    dbg!(&config.query, &config.target_file, file_content);
}

struct Config {
    target_file: String,
    query: String,
}

fn parse_config(args: &[String]) -> Config {
    let target_file = &args[1];
    let query = &args[2];

    Config { 
        target_file: target_file.clone(), 
        query: query.clone() 
    }
}
