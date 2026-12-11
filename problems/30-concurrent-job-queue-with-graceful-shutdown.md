# 30: Concurrent Job Queue with Graceful Shutdown

**Difficulty:** Advanced  
**Primary concepts:** Concurrency, channels, worker pools, backpressure, lifecycle  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build a bounded concurrent job queue with a configurable number of workers. Producers submit jobs; workers process them and report results. The queue must provide backpressure when full, support graceful shutdown that stops accepting new work and drains accepted jobs, and support cancellation for work that has not started. Define how in-progress jobs behave during shutdown.

## Objectives

By completing this challenge, you should be able to:

- Implement a bounded queue and worker pool.
- Track accepted, completed, failed and cancelled jobs.
- Define shutdown and cancellation semantics.
- Prevent goroutine/thread leaks and double completion.
- Test queue saturation, worker failure, cancellation, graceful drain, repeated shutdown and concurrent producers.
- Document the state machine and key invariants.

## Lessons to learn

- Understand producer-consumer architecture and bounded backpressure.
- Coordinate worker lifecycles and shutdown.
- Distinguish queued cancellation from in-flight cancellation.
- Design concurrent systems around explicit states and invariants.
- Consider observability and failure reporting.

## Language-specific learning lenses

Rust: practise channels, threads, shared state, ownership transfer and optionally async task cancellation.
Go: practise goroutines, channels, `context.Context`, `sync.WaitGroup` and channel-closing rules.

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
