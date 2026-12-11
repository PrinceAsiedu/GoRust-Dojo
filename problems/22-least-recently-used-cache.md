# 22: Least Recently Used Cache

**Difficulty:** Advanced  
**Primary concepts:** Hash maps, linked ordering, API design, invariants  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement an LRU cache with fixed positive capacity and `Get(key)` / `Put(key, value)` operations. A successful `Get` and an update through `Put` make the key most recently used. Inserting beyond capacity evicts the least recently used key. Target O(1) average operation time.

## Objectives

By completing this challenge, you should be able to:

- Implement and document cache invariants.
- Support updates, misses and eviction.
- Define behaviour for zero or invalid capacity.
- Test recency changes, repeated updates, eviction order and capacity one.
- Benchmark against a simpler map-plus-scan reference implementation.

## Lessons to learn

- Combine key lookup with ordered recency tracking.
- Maintain invariants across multiple data structures.
- Design predictable cache APIs.
- Understand the complexity and implementation trade-offs of linked structures.

## Language-specific learning lenses

Rust: consider a safe arena/index-based doubly linked list or a carefully justified standard-library structure; explain ownership trade-offs.
Go: practise maps plus linked-list elements, pointer manipulation and encapsulation.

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
