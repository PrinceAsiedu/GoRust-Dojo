# 16: Power Set Generator with Limits

**Difficulty:** Intermediate–Advanced  
**Primary concepts:** Backtracking, recursion, combinatorics, resource limits  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given a list of distinct values, generate its power set (all subsets). Preserve a deterministic order: subsets ordered by size, then lexicographically by original input positions. Add a maximum-output limit so the program refuses or truncates safely before attempting an impractically large result.

## Objectives

By completing this challenge, you should be able to:

- Implement recursive backtracking and an iterative alternative.
- Define output ordering precisely.
- Estimate output size before generation.
- Handle empty input and resource limits.
- Explain why output size grows exponentially.

## Lessons to learn

- Understand backtracking and combinatorial explosion.
- Design APIs with resource limits.
- Separate generation order from representation.
- Consider memory usage when output itself is exponential.

## Language-specific learning lenses

Rust: practise recursive functions, borrowing input, cloning selected values and checked size calculations.
Go: practise recursive closures/functions, slice copying and overflow-safe capacity estimates.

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
