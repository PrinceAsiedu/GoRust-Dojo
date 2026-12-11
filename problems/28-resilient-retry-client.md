# 28: Resilient Retry Client

**Difficulty:** Advanced  
**Primary concepts:** Retries, backoff, jitter, cancellation, fault handling  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement a reusable operation runner that retries a failing operation according to a policy. Support maximum attempts, exponential backoff, optional jitter, retryable-error classification and cancellation/deadline handling. Never retry non-retryable errors. Make waiting injectable so tests do not need real delays.

## Objectives

By completing this challenge, you should be able to:

- Define retry policy and operation interfaces/functions.
- Implement bounded exponential backoff with overflow-safe duration calculation.
- Add jitter as an optional policy.
- Respect cancellation/deadlines.
- Test success on first attempt, eventual success, exhausted attempts, non-retryable errors and cancellation.
- Document idempotency risks and why retrying side effects can be dangerous.

## Lessons to learn

- Understand transient versus permanent failures.
- Avoid retry storms with backoff and jitter.
- Make time and waiting testable.
- Treat retries as a resilience policy, not a universal fix.
- Consider idempotency and duplicate side effects.

## Language-specific learning lenses

Rust: practise closures, `Result`, `Duration`, cancellation patterns and async-runtime trade-offs.
Go: practise function values, `context.Context`, timers and error wrapping.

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
