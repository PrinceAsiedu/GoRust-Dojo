# 08: Two-Sum with Multiple Results

**Difficulty:** Intermediate  
**Primary concepts:** Hash maps, indices, duplicate handling, complexity  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given an integer array and target, return all unique index pairs `(i, j)` such that `i < j` and `values[i] + values[j] == target`. A value may participate in multiple pairs if the indices differ. Return pairs in lexicographic index order. Avoid returning duplicate index pairs.

## Objectives

By completing this challenge, you should be able to:

- Implement a hash-map-based approach.
- Define and handle integer-overflow behaviour explicitly.
- Return index pairs, not just values.
- Test duplicates, negative values, no solution, multiple solutions and repeated equal values.
- Compare the one-pair variant with the all-pairs requirement.

## Lessons to learn

- Use complement lookup to reduce search complexity.
- Distinguish duplicate values from duplicate index pairs.
- Understand how output requirements affect complexity.
- Consider overflow as part of correctness.

## Language-specific learning lenses

Rust: practise `HashMap` entry/lookups, integer types and safe indexing.
Go: practise map lookups, integer-width considerations and slice-based result construction.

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
