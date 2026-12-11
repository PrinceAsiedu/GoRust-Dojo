# 01: Configurable FizzBuzz Engine

**Difficulty:** Beginner  
**Primary concepts:** Control flow, functions, validation, collections  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build a reusable FizzBuzz engine driven by configuration rather than hard-coded conditions.

Given a positive upper bound `n` and an ordered list of rules, produce one output for every integer from 1 through `n`. Each rule contains a positive divisor and a replacement string. For each number, concatenate the replacement strings for every rule whose divisor divides that number. Preserve rule order. If no rule matches, output the number as text.

Example: `n = 15`, rules `(3, "Fizz")` and `(5, "Buzz")` produce `Fizz` for 3, `Buzz` for 5, and `FizzBuzz` for 15.

## Objectives

By completing this challenge, you should be able to:

- Define a rule type and a reusable function that accepts configuration.
- Validate that `n` is positive and every divisor is greater than zero.
- Preserve the order of matching rules.
- Return a sequence of strings; do not print from the core function.
- Add tests for no matches, one match, multiple matches, rule ordering, invalid divisors and boundary values.
- Include a small command-line interface or example program.

## Lessons to learn

- Separate core logic from input/output.
- Use data-driven design instead of hard-coded branches.
- Validate inputs at a clear boundary.
- Design tests around behaviour and edge cases.
- Compare iteration and collection idioms in Rust and Go.

## Language-specific learning lenses

Rust: practise structs, slices, borrowing rule data, `Result`-based validation and iterators.
Go: practise structs, slices, functions, explicit errors and table-driven tests.

## Deliverables

For each language implementation, submit:

1. Working source code with a clear public API or entry point.
2. Automated unit tests, including the required edge cases.
3. A short explanation of the algorithm and important design decisions.
4. Time and space complexity analysis where applicable.
5. A brief note on what was idiomatic, difficult or surprising in that language.

## Completion checklist

- [ ] I can explain the problem and its assumptions without reading the code.
- [ ] I designed the approach before implementing it.
- [ ] The implementation handles the stated edge cases.
- [ ] Tests pass.
- [ ] I can explain the complexity and trade-offs.
- [ ] I documented at least one lesson learned.
- [ ] I committed the work with a meaningful commit message.

## Review questions

1. What assumption in the problem statement most influenced your design?
2. Which edge case was easiest to overlook?
3. What would you change if this needed to run at much larger scale?
4. What did Rust make explicit that Go handled differently, or vice versa?
5. What would you test or measure before using this implementation in production?

## Stretch goals

Only attempt these after the core requirements and tests are complete. Prefer one well-understood extension over several unfinished ones.
