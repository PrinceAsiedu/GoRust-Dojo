# 03: Palindrome Analyzer

**Difficulty:** Beginner  
**Primary concepts:** String normalization, Unicode, predicates, testing  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build a palindrome analyzer that determines whether text reads the same forwards and backwards after applying a documented normalization policy.

Provide at least two modes: strict comparison and normalized comparison. In normalized mode, ignore whitespace and punctuation and compare case-insensitively. State how non-ASCII letters are handled; do not silently claim full Unicode case folding if your implementation only handles ASCII.

## Objectives

By completing this challenge, you should be able to:

- Implement strict and normalized checks as separate operations.
- Define normalization rules before implementation.
- Avoid mutating caller-owned input.
- Test empty input, one-character input, punctuation, mixed case, whitespace, numbers and non-ASCII text.
- Explain the time and space complexity.

## Lessons to learn

- Separate normalization from the core predicate.
- Treat text-processing policy as part of the specification.
- Understand two-pointer scanning.
- Write tests for policy boundaries, not just familiar examples.

## Language-specific learning lenses

Rust: practise character iteration, ownership and borrowing slices/strings.
Go: practise strings, runes, helper functions and table-driven tests.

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
