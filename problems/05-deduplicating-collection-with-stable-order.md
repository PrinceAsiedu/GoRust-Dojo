# 05: Deduplicating Collection with Stable Order

**Difficulty:** Beginner  
**Primary concepts:** Sets, slices/vectors, ordering, generics  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Create a reusable deduplication function that removes repeated values while preserving the first occurrence of each value.

Start with integers, then generalize to any hashable/equatable type supported by the language. The output order must match the order of first appearances in the input. Do not sort the collection.

## Objectives

By completing this challenge, you should be able to:

- Preserve first-seen order.
- Avoid quadratic nested-loop solutions in the primary implementation.
- Provide tests for empty input, all-unique values, all-duplicates, negative values and repeated values at different positions.
- Explain the equality/hash requirements for a generic version.

## Lessons to learn

- Combine a membership structure with an ordered output sequence.
- Understand the difference between uniqueness and sorting.
- Consider generic constraints and hashability.
- Analyse expected linear-time behaviour.

## Language-specific learning lenses

Rust: practise `HashSet`, generics, trait bounds and ownership when moving or cloning values.
Go: practise maps as sets, generics with comparable constraints and slice allocation.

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
