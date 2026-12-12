// Configurable rules for modifying the FizzBuzz output

// Struct representing a rule for FizzBuzz
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub divisor: u64,
    pub output: String,
}

// Enum representing errors that can occur during FizzBuzz evaluation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FizzBuzzError {
    InvalidLimit,
    InvalidDivisor { index: usize, divisor: u64 },
}

// Implements the Display trait for FizzBuzzError
impl std::fmt::Display for FizzBuzzError {
    // this lets us use `{}` to format the error
    // this is the implementation of `fmt` for `FizzBuzzError`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FizzBuzzError::InvalidLimit => write!(f, "limit must be greater than 0"),
            FizzBuzzError::InvalidDivisor { index, divisor } => write!(
                f,
                "rule {} has invalid divisor {} (must be > 0)",
                index + 1,
                divisor
            ),
        }
    }
}

// Implements the Error trait for FizzBuzzError.
// Implementing `Error` is optional, but it allows us to use `{:?}` to format the error.
impl std::error::Error for FizzBuzzError {}

// Validates the given rules for FizzBuzz
fn validate_rules(rules: &[Rule]) -> Result<(), FizzBuzzError> {
    // loop through rules and return error if any divisor is 0
    // iter() gives us an iterator over the rules, and enumerate() gives us the index and value
    for (index, rule) in rules.iter().enumerate() {
        if rule.divisor == 0 {
            return Err(FizzBuzzError::InvalidDivisor {
                index,
                divisor: rule.divisor,
            });
        }
    }
    Ok(())
}

// Evaluates a number against the given rules and returns the result
fn evaluate_number(n: u64, rules: &[Rule]) -> String {
    let mut result = String::new();
    let mut matched = false;

    for rule in rules {
        if n % rule.divisor == 0 {
            result.push_str(&rule.output);
            matched = true;
        }
    }
    if matched { result } else { n.to_string() }
}

// Sequence generator for FizzBuzz
pub fn generate_sequence(limit: u64, rules: &[Rule]) -> Result<Vec<String>, FizzBuzzError> {
    // check that limit is positive
    if limit == 0 {
        return Err(FizzBuzzError::InvalidLimit);
    }

    // validate rules once before sequence generation loop.
    validate_rules(rules)?;

    let mut result = Vec::with_capacity(limit as usize); // allocate capacity for the result vector.
    for n in 1..=limit {
        result.push(evaluate_number(n, rules));
    }
    Ok(result)
}

// Add tests for the FizzBuzz sequence generator
#[cfg(test)]
mod tests {
    use super::*;

    fn rule(divisor: u64, output: &str) -> Rule {
        Rule {
            divisor,
            output: output.to_string(),
        }
    }

    #[test]
    fn no_match_returns_number() {
        let out = generate_sequence(2, &[rule(3, "fizz")]).unwrap();
        assert_eq!(out, vec!["1", "2"]);
    }

    #[test]
    fn single_match() {
        let out = generate_sequence(3, &[rule(3, "fizz")]).unwrap();
        assert_eq!(out, vec!["1", "2", "fizz"]);
    }

    #[test]
    fn multiple_matches_preserve_rule_order() {
        let rules = [rule(3, "Fizz"), rule(5, "Buzz")];
        let out = generate_sequence(15, &rules).unwrap();
        assert_eq!(out[14], "FizzBuzz");

        let reversed = [rule(5, "Buzz"), rule(3, "Fizz")];
        let out = generate_sequence(15, &reversed).unwrap();
        assert_eq!(out[14], "BuzzFizz");
    }

    #[test]
    fn invalid_divisor_is_rejected() {
        let err = generate_sequence(5, &[rule(0, "Bad")]).unwrap_err();
        assert_eq!(
            err,
            FizzBuzzError::InvalidDivisor {
                index: 0,
                divisor: 0
            }
        );
    }

    #[test]
    fn invalid_limit_is_rejected() {
        let err = generate_sequence(0, &[rule(3, "fizz")]).unwrap_err();
        assert_eq!(err, FizzBuzzError::InvalidLimit);
    }

    #[test]
    fn boundary_n_one() {
        let out = generate_sequence(1, &[rule(2, "Even")]).unwrap();
        assert_eq!(out, vec!["1"]);
    }
}
