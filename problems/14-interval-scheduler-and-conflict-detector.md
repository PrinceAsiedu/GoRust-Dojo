# 14: Interval Scheduler and Conflict Detector

**Difficulty:** Intermediate  
**Primary concepts:** Sorting, intervals, boundary semantics  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given a collection of time intervals, determine which overlap and produce a merged list of occupied intervals. Treat intervals as half-open `[start, end)` so an interval ending at 10 does not conflict with one beginning at 10. Reject intervals where `start >= end`.

## Objectives

By completing this challenge, you should be able to:

- Validate intervals.
- Sort by start, then end.
- Merge only when intervals overlap under half-open semantics.
- Return merged intervals and optionally report original conflicting pairs.
- Test touching boundaries, nested intervals, identical intervals, invalid ranges and empty input.

## Lessons to learn

- Understand interval sorting and sweep-style algorithms.
- Make boundary semantics explicit.
- Separate normalization from conflict reporting.
- Recognize interval logic in calendars, schedulers and resource allocation.

## Language-specific learning lenses

Rust: practise custom structs, sorting closures and ownership of collections.
Go: practise structs, sorting slices and clear validation errors.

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
