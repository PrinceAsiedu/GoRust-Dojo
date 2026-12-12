mod fizzbuzz;

use fizzbuzz::{Rule, generate_sequence};
use std::io::{self, Write};

fn read_line(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;
    if bytes == 0 {
        return Err("unexpected end of input".to_string());
    }
    Ok(input.trim().to_string())
}

fn read_u64(prompt: &str) -> Result<u64, String> {
    let input = read_line(prompt)?;
    input
        .parse::<u64>()
        .map_err(|_| format!("invalid positive whole number: {input:?}"))
}

fn run() -> Result<(), String> {
    let limit = read_u64("Enter the maximum number: ")?;
    let rule_count = read_u64("How many rules would you like to add?")?;

    let mut rules: Vec<Rule> = Vec::with_capacity(rule_count as usize);
    for index in 1..=rule_count {
        println! {"\nRule {index}"};
        let divisor = read_u64("Enter divisor: ")?;
        let output = read_line("Enter replacement text: ")?;
        rules.push(Rule { divisor, output });
    }
    
    let sequence = generate_sequence(limit, &rules).map_err(|e| e.to_string())?;
    println!("\n=== FizzBuzz Result ===\n");
    println!("{}", sequence.join(", "));
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
