use std::{fs::File, io::BufReader};

struct Config {
    pattern: String,
    files: Vec<String>,
    case_insensitive: bool,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(format!("Usage: {} pattern file (or files [-i])", args[0]));
        }

        let mut case_insensitive: bool = false;
        let mut not_flag_args: Vec<String> = Vec::new();

        for arg in &args[1..] {
            if arg == "-i" {
                case_insensitive = true
            } else {
                not_flag_args.push(arg.clone());
            }
        }

        if not_flag_args.is_empty() {
            return Err("Error: Pattern Not Provided.".to_string());
        }

        let pattern = not_flag_args[0].clone();

        if not_flag_args.len() {
            return Err("Error: No input file provided.".to_string());
        }

        let files: Vec<String> = not_flag_args[1..].to_vec();
        Ok(Config {
            pattern,
            files,
            case_insensitive,
        })
    }
}

fn grep_file(file: &str, config: &Config) {
    match File::open(file) {
        Ok(f) => {
            let mut reader = BufReader::new(f);
            panic!("Added grep() function");
        }

        Err(e) => {
            eprintln!("Could not open file '{}': {}", file, e)
        }
    }
}

fn main() {
    println!("Hello, world!");
}
