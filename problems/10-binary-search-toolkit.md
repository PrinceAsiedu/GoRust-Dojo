# 10: Binary Search Toolkit

**Difficulty:** Intermediate  
**Primary concepts:** Searching, invariants, generic comparisons, boundaries  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement a binary-search toolkit for a sorted sequence: find any matching index, find the first occurrence, find the insertion position, and determine the lower and upper bounds of a target.

The input is assumed to be sorted in non-decreasing order. Document that precondition and test duplicate values and targets outside the range.

## Objectives

By completing this challenge, you should be able to:

- Implement iterative versions of all operations.
- Use half-open or closed interval conventions consistently.
- Avoid integer overflow in midpoint calculation.
- Test empty and single-element inputs, duplicates, and targets below, within and above the range.
- Explain the loop invariant for each operation.

## Lessons to learn

- Understand binary-search invariants.
- Distinguish finding a match from finding a boundary.
- Use sorted-input preconditions explicitly.
- Learn how off-by-one errors arise and how tests expose them.

## Language-specific learning lenses

Rust: practise slices, indices, generic ordering bounds and safe access.
Go: practise slice bounds, comparator functions and standard-library search helpers as a comparison.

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
