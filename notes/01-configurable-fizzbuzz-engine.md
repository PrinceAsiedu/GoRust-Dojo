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

## Go (`go/fizzbuzz`)
### Done
- Core logic separated from I/O (`generateSequence`, `evaluateNumber`, `validateRules`).
- Rule-order-preserving configurable rules.
- Validates inputs before the generation loop: rejects `max <= 0` and invalid divisors (`<= 0`) with wrapped/typed errors (`ErrInvalidMax`, `ErrInvalidDivisor`).
- `generateSequence` returns `([]string, error)` and propagates validation errors (no silent ignore).
- CLI uses `bufio` line input, trims input, checks parse/EOF errors, validates negative rule count, and reports errors to stderr.
- `go vet ./...` passes.

### Needs improvement / yet to add
- **Tests (phased / next):** `go/fizzbuzz/*_test.go` not written yet. Planned table-driven tests: no match, single match, multiple matches (rule-order preserved), invalid divisor, invalid max, boundary `n=1`.
- Consider moving core logic to a non-`main` package for reuse/import ergonomics (tests can still live in `package main` for now).
- Consider a non-interactive mode (args) for easier scripted/manual testing.
- Minor: rule validation error currently reports 0-based rule index; align to 1-based if desired for user-facing consistency.

## Tests added
- Rust: 6 unit tests in `src/fizzbuzz.rs` (`cargo test` passes).
- Go: **pending (phased)** — no test file yet; to be added next.

## Known limitations / follow-up
- Rust core meets the main spec requirements; remaining work is mostly polish/ergonomics.
- Go core validation/error handling is now in place, but automated tests are still pending (next phase).
- Next: add Go table-driven tests, then add CI (`.github/workflows`) to run Rust/Go tests.
