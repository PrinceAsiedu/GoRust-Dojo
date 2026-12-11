# 26: Priority-Based Task Scheduler

**Difficulty:** Advanced  
**Primary concepts:** Heaps, scheduling, state transitions, cancellation  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement an in-memory task scheduler. Each task has an ID, priority, submission time and payload. Higher priority runs first; ties use earlier submission time, then task ID. Support enqueue, fetch-next, cancel-by-ID and pending-count operations. Define how cancellation interacts with tasks already fetched.

## Objectives

By completing this challenge, you should be able to:

- Use a priority queue/heap.
- Enforce deterministic tie-breaking.
- Support cancellation without corrupting heap invariants.
- Test equal priorities, cancellation of root/non-root tasks, empty queue and duplicate IDs.
- Discuss lazy deletion versus indexed-heap approaches.

## Lessons to learn

- Understand priority queues and heap invariants.
- Model task lifecycle transitions.
- Design cancellation semantics.
- Compare implementation complexity and performance trade-offs.

## Language-specific learning lenses

Rust: practise `BinaryHeap`, ordering implementations and ownership of task payloads.
Go: practise `container/heap`, interfaces and map-assisted cancellation.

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
