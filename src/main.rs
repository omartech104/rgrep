struct Config {
    pattern: String,
    files: Vec<String>,
    case_insensitive: bool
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

       Ok(Config { pattern: "HI", files: "Hello.txt", case_insensitive: true })
   }
}

fn main() {
    println!("Hello, world!");
}
