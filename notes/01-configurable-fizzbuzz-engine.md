# 01 - Configurable FizzBuzz Engine

## Problem summary / assumptions
- Input: positive upper bound `n` (`limit`/`max`) and an ordered list of rules `(divisor, output)`.
- Output: sequence for `1..=n`; for each number concatenate outputs of matching rules in rule order; if none match, emit the number as text.
- Assumption (current code): divisors must be non-zero; invalid input should be rejected.

## Approach / design
- Data model: `Rule { divisor, output }` + `generate_sequence`/`generateSequence` as the core API.
- Logic: for each number, scan rules in order, append matching outputs; fall back to the number string when no rule matches.
- I/O kept at the edge (`main`/CLI reads input and prints result).

## Complexity
- Time: `O(n * r)` for `n` numbers and `r` rules.
- Space: `O(n * r)` worst-case for the returned/output strings (plus `O(1)` auxiliary state).

## Rust (`rust/fizzbuzz`)
### Done
- Core logic separated from I/O (`generate_sequence`, `evaluate_number`).
- Rule-order-preserving configurable rules.
- Validates divisor `0` (`Result<_, String>`).
- Interactive CLI/example program.
- `cargo test` passes (builds).

### Needs improvement / yet to add
- Validate `n > 0` (currently `0` returns an empty sequence).
- Add automated unit tests (required): no match, single match, multiple matches, rule ordering, invalid divisor, boundary values.
- Clarify empty-rule/empty-output behavior; improve error type (typed error vs `String`).
- Harden CLI (input/exit handling, optional non-interactive mode); remove dead commented code / document public API.

## Go (`go/fizzbuzz`)
### Done
- Basic configurable implementation (`Rule`, `validateRules`, `evaluateNumber`, `generateSequence`).
- Rule order preserved; simple interactive CLI/example program.
- `go vet ./...` passes.

### Needs improvement / yet to add
- `validateRules` error is ignored in `generateSequence` (invalid rules not surfaced).
- No validation for `max > 0`; numeric parsing errors are ignored (`Sscanf` result discarded), so bad input can become `0`.
- `Scanln` reads one token (multi-word outputs break) and input/EOF errors are not handled.
- Core API is not test-friendly (`package main`, no error returns from sequence generation); uses `int` without domain checks.
- Add automated table-driven tests for required cases (no/single/multiple match, rule ordering, invalid divisor, boundaries).
- Add clearer usage/input handling and explicit Go-specific design notes as implementation matures.

## Tests added
- Rust: none yet (0 tests).
- Go: none yet (`go test ./...` reports no test files).

## Known limitations / follow-up
- Neither implementation fully meets the spec yet (missing validation/tests and Go error propagation).
- Next: add tests first, then fix validation/error handling and tighten CLI/API.
