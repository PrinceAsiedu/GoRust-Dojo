// Configurable rules for modifying the FizzBuzz output

pub struct Rule {
    pub divisor: u64,
    pub output: String,
}

// Validates the given rules for FizzBuzz
fn validate_rules(rules: &[Rule]) -> Result<(), String> {
    for rule in rules {
        if rule.divisor == 0 {
            return Err("Divisor cannot be 0!".to_string());
        }
    }
    Ok(())
}

// Evaluates a number against the given rules and returns the result
fn evaluate_number(n: u64, rules: &[Rule]) -> String {
    let mut result = String::new();
    // boolean to track whether rule matches
    let mut matched = false;

    for rule in rules {
        if n % rule.divisor == 0 {
            result.push_str(&rule.output);
            matched = true;
        }
    }
    if !matched {
        result = n.to_string();
    }

    result
}

// Sequence generator for FizzBuzz
pub fn generate_sequence(limit: u64, rules: &[Rule]) -> Result<Vec<String>, String> {
    // validate rules before generating sequence
    validate_rules(rules)?;
    let mut result = Vec::new();
    for n in 1..=limit {
        result.push(evaluate_number(n, rules));
    }

    Ok(result)
}

// pub fn fizzybuzzy(n: u64, rules: &[Rule]) -> Result<String, String> {
//     if n == 0 {
//         return Err("Try again with a number greater than 0! (e.g. 10)".to_string());
//     }
//     validate_rules(rules)?;
//     let result = evaluate_number(n, rules);
//     Ok(result)
// }
