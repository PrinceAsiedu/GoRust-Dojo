# 01 - Configurable FizzBuzz Engine

## Problem summary / assumptions
- Input: positive upper bound `n` (`limit`/`max`) and an ordered list of rules `(divisor, output)`.
- Output: sequence for `1..=n`; for each number concatenate outputs of matching rules in rule order; if none match, emit the number as text.
- Assumptions: `n > 0`, every divisor `> 0`. Empty rule list is allowed (produces plain numbers).

## Approach / design
- Data model: `Rule { divisor, output }` + a core sequence generator.
- Logic: validate inputs once, then for each number scan rules in order, append matching outputs; fall back to the number string when no rule matches.
- I/O kept at the edge (`main`/CLI reads input and prints result).

## Complexity
- Time: `O(n * r)` for `n` numbers and `r` rules (`r` divisor checks per number, plus one validation pass).
- Space: `O(total output chars)` for the returned sequence (plus `O(1)` auxiliary state).

## Rust (`rust/fizzbuzz`)
### Done
- Core logic separated from I/O (`generate_sequence`, `evaluate_number`).
- Rule-order-preserving configurable rules.
- Validates inputs before the generation loop: rejects `limit == 0` (`InvalidLimit`) and divisor `0` (`InvalidDivisor` with rule index).
- Typed error (`FizzBuzzError`) implements `Display` + `Error`.
- Preallocates result vector (`Vec::with_capacity`).
- Interactive CLI/example program with EOF/parse-error handling and stderr error reporting.
- Automated unit tests added (6): no match, single match, multiple matches (rule-order preserved), invalid divisor, invalid limit, boundary `n=1`.

### Needs improvement / yet to add
- Clarify/document empty-output-string policy (currently allowed).
- Consider a non-interactive mode (args) for easier scripted/manual testing.
- Consider exposing a library target/API docs if this grows beyond a small exercise.
- Go implementation still needs the same level of validation/error handling and tests (see below).

## Go (`go/fizzbuzz`)
### Done
- Basic configurable implementation (`Rule`, `validateRules`, `evaluateNumber`, `generateSequence`).
- Rule order preserved; simple interactive CLI/example program.
- `go vet ./...` passes (current committed version).

### Needs improvement / yet to add
- `validateRules` error is ignored in `generateSequence` (invalid rules not surfaced) and only checks `== 0` (negative divisors not rejected).
- No validation for `max > 0`; numeric parsing errors are ignored (`Sscanf` result discarded), so bad input can become `0`.
- `Scanln` reads one token (multi-word outputs break) and input/EOF errors are not handled.
- Core API is not test-friendly (`package main`, no error returns from sequence generation); uses `int` without domain checks.
- Add automated table-driven tests for required cases (no/single/multiple match, rule ordering, invalid divisor, boundaries).
- Add clearer usage/input handling and explicit Go-specific design notes as implementation matures.

## Tests added
- Rust: 6 unit tests in `src/fizzbuzz.rs` (`cargo test` passes).
- Go: none yet (`go test ./...` reports no test files).

## Known limitations / follow-up
- Rust core meets the main spec requirements; remaining work is mostly polish/ergonomics.
- Go implementation is still behind (missing validation propagation, robust input handling, and tests).
- Next: bring Go up to the same standard as Rust, then add CI (`.github/workflows`) to run Rust/Go tests.
