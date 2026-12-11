# 24: Concurrent Safe Counter and Aggregator

**Difficulty:** Advanced  
**Primary concepts:** Concurrency, synchronization, race conditions, atomics  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Create a counter that supports concurrent increments, reads and resets. Then build an aggregator that launches multiple workers to process batches of integers and safely returns the total and count. Define whether reset is atomic relative to concurrent increments.

## Objectives

By completing this challenge, you should be able to:

- Implement a mutex-protected counter.
- Implement an atomic counter where supported and compare semantics.
- Build a worker-based aggregator.
- Ensure all workers finish before returning.
- Test high contention and run the language's race/concurrency diagnostics.

## Lessons to learn

- Understand data races and critical sections.
- Choose between locks and atomics based on semantics.
- Coordinate worker lifecycles.
- Define linearization and reset behaviour precisely.

## Language-specific learning lenses

Rust: practise `Arc`, `Mutex`, atomics, threads and `Send`/`Sync` concepts.
Go: practise goroutines, `sync.Mutex`, `sync/atomic`, `WaitGroup` and `go test -race`.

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
