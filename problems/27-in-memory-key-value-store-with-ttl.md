# 27: In-Memory Key-Value Store with TTL

**Difficulty:** Advanced  
**Primary concepts:** Storage abstractions, expiration, clocks, concurrency  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build an in-memory key-value store with `Set`, `Get`, `Delete` and `Keys` operations. Add optional time-to-live (TTL) per entry. Expired entries must not be returned by `Get` or included in `Keys`. Use an injectable clock for deterministic tests. Add a thread-safe version after the single-threaded version works.

## Objectives

By completing this challenge, you should be able to:

- Define store and entry abstractions.
- Support entries with and without expiration.
- Ensure expired values behave consistently across operations.
- Test exact expiration boundaries, overwrite, delete, missing keys and clock advancement.
- Discuss eager cleanup versus lazy expiration.

## Lessons to learn

- Separate storage semantics from cleanup strategy.
- Use clocks as dependencies for testability.
- Understand TTL and cache expiration.
- Add synchronization without hiding data ownership and consistency rules.

## Language-specific learning lenses

Rust: practise `HashMap`, `Option`, `Instant`/`Duration`, `Arc` and `RwLock`.
Go: practise maps, `time.Time`, mutexes/RWMutex and interface-based clock injection.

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
