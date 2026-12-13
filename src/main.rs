mod validator;

use std::env;
use std::fs;

fn print_usage() {
    println!("=== CLI Mini JSON Validator ===");
    println!("Usage:");
    println!("  cargo run -- <file.json>      Validate a JSON file");
    println!("  cargo run -- --text '<json>'  Validate a raw JSON string");
    println!("  cargo run -- --help           Show this help message");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let first = args[1].as_str();

    let (label, content) = if first == "--help" || first == "-h" {
        print_usage();
        return;
    } else if first == "--text" || first == "-t" {
        if args.len() < 3 {
            println!("Error: missing JSON text after {}.", first);
            print_usage();
            return;
        }
        ("<text>".to_string(), args[2].clone())
    } else {
        match fs::read_to_string(first) {
            Ok(text) => (first.to_string(), text),
            Err(err) => {
                println!("Error reading file '{}': {}", first, err);
                return;
            }
        }
    };

    match validator::validate_json(&content) {
        Ok(()) => {
            println!("VALID: {}", label);
        }
        Err(err) => {
            println!("INVALID: {}", label);
            err.print();
        }
    }
}