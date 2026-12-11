# 23: Token-Bucket Rate Limiter

**Difficulty:** Advanced  
**Primary concepts:** Time, state, concurrency, deterministic testing  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement a token-bucket rate limiter. Configuration includes bucket capacity and refill rate (tokens per second). Each request attempts to consume a specified positive number of tokens. The limiter must reject requests that exceed available tokens and must never exceed capacity. Define how elapsed time is supplied so tests can use a controllable clock.

## Objectives

By completing this challenge, you should be able to:

- Implement token refill based on elapsed time.
- Support an injectable clock or explicit timestamp input for deterministic tests.
- Validate configuration and request cost.
- Make concurrent access safe in the final version.
- Test bursts, refill, capacity ceiling, clock edge cases and concurrent requests.

## Lessons to learn

- Understand token-bucket rate limiting.
- Separate time acquisition from business logic.
- Avoid flaky tests based on sleeping.
- Protect shared mutable state under concurrency.

## Language-specific learning lenses

Rust: practise `Instant`/`Duration`, mutexes and error-aware APIs.
Go: practise `time.Time`/`time.Duration`, mutexes and race-detector testing.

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
