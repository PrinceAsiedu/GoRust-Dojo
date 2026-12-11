mod fizzbuzz;
use fizzbuzz::{Rule, generate_sequence};
use std::io::{self, Write};

fn read_user_input(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    // This flushes the output buffer to ensure the prompt is displayed before reading input.
    io::stdout().flush().map_err(|error| error.to_string())?;
    let mut input = String::new();
    // This reads a line from stdin, storing it in the `input` variable.
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| error.to_string())?;
    Ok(input.trim().to_string())
}

fn read_number(prompt: &str) -> Result<u64, String> {
    let input = read_user_input(prompt)?;
    input
        .parse::<u64>()
        .map_err(|_| "Please enter a valid positive whole number".to_string())
}

fn run() -> Result<(), String> {
    let limit = read_number("Enter the maximum number: ")?;
    let rule_count = read_number("How many rules would you like to add?")?;
    let mut rules: Vec<Rule> = Vec::new();
    for index in 1..=rule_count {
        println! {"\nRule {index}"};
        let divisor = read_number("Enter divisor: ")?;
        let output = read_user_input("Enter replacement text: ")?;
        rules.push(Rule { divisor, output });
    }

    let sequence = generate_sequence(limit, &rules)?;
    println!("\n=== FizzBuzz Result ===\n");
    println!("{}", sequence.join(", "));
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        println!("Error: {}", error);
    }
}
