# 09: Bracket Expression Validator

**Difficulty:** Intermediate  
**Primary concepts:** Stacks, parsing, state machines  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Write a validator for expressions containing `()`, `[]` and `{}`. All other characters are ignored in the baseline. An expression is valid only if every closing bracket matches the most recent unmatched opening bracket and no opening bracket remains at the end.

## Objectives

By completing this challenge, you should be able to:

- Use a stack rather than repeated string replacement.
- Return a useful result that can include the position of the first mismatch.
- Test nested brackets, sequential groups, mismatched types, early closing brackets, missing closers and empty input.
- Keep bracket matching logic easy to extend.

## Lessons to learn

- Understand last-in, first-out data structures.
- Model parsing as a stateful scan.
- Return diagnostics, not only a boolean, when useful.
- Recognize stack patterns used in compilers and parsers.

## Language-specific learning lenses

Rust: practise `Vec` as a stack, enums and pattern matching.
Go: practise slices as stacks, maps or switch statements for matching pairs.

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
