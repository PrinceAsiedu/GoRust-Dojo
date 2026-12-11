# 13: First Unique Event in a Stream

**Difficulty:** Intermediate  
**Primary concepts:** Queues, maps, streaming state, API contracts  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Design a data structure that accepts events one at a time and can report the earliest event value that has appeared exactly once. Provide `Add(value)` and `FirstUnique()` operations. Define whether values are integers or strings and ensure the design handles repeated values correctly as the stream grows.

## Objectives

By completing this challenge, you should be able to:

- Implement the data structure with a queue-like ordering structure and frequency map, or justify an alternative.
- Ensure stale/repeated candidates are removed or skipped efficiently.
- Define the empty-result representation.
- Test transitions from unique to repeated, multiple unique values, and a stream with no unique value.
- State amortized complexity.

## Lessons to learn

- Combine ordering and frequency information.
- Understand amortized cleanup of stale queue entries.
- Design stateful APIs with clear empty-state semantics.
- Recognize patterns used in event processing.

## Language-specific learning lenses

Rust: practise `VecDeque`, `HashMap`, mutable borrowing and option results.
Go: practise slices or container/list, maps, pointer receivers and API design.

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
