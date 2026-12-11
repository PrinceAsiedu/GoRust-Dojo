# 06: Second Distinct Maximum with Streaming Input

**Difficulty:** Beginner–Intermediate  
**Primary concepts:** Single-pass algorithms, option types, streaming  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Find the second-largest distinct integer in a sequence. Implement both a slice-based function and a streaming version that consumes values one at a time without retaining the entire input.

Return an explicit 'not found' result when fewer than two distinct values exist. Do not sort the input.

## Objectives

By completing this challenge, you should be able to:

- Implement a one-pass solution.
- Correctly handle duplicates, negative values and integer extremes.
- Represent absence explicitly rather than using a magic number.
- Test empty input, one distinct value, repeated maximums and descending/ascending sequences.
- Compare memory use of slice-based and streaming approaches.

## Lessons to learn

- Maintain a small amount of state to solve a problem in one pass.
- Distinguish missing data from valid numeric values.
- Learn how streaming changes API design.
- Avoid unnecessary sorting.

## Language-specific learning lenses

Rust: practise `Option`, pattern matching and iterator consumption.
Go: practise explicit `(value, ok)` or pointer/result conventions and streaming iteration.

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
