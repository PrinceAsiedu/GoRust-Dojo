# 11: Merge Sorted Streams

**Difficulty:** Intermediate  
**Primary concepts:** Two pointers, iterators, streaming, stable merge  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Merge two sorted integer inputs into one sorted output. Then implement a streaming variant that reads from two sorted iterators/readers and emits the next smallest item without loading both complete inputs into memory.

When values are equal, preserve stable source precedence: values from the first input are emitted before equal values from the second.

## Objectives

By completing this challenge, you should be able to:

- Implement slice-based and streaming variants.
- Handle exhausted inputs and duplicate values.
- Do not sort the concatenated inputs in the primary solution.
- Test empty inputs, unequal lengths, identical values and interleaved sequences.
- Compare memory and time complexity.

## Lessons to learn

- Use two-pointer merging.
- Understand stable ordering.
- Design iterator/reader-oriented APIs.
- Learn why merge is a building block for merge sort and external sorting.

## Language-specific learning lenses

Rust: practise iterators, borrowing and iterator adapters.
Go: practise interfaces/iterators where appropriate, readers and explicit streaming loops.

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
