# 18: Cycle Detection and Linked Structure Inspection

**Difficulty:** Intermediate–Advanced  
**Primary concepts:** Pointers, linked structures, cycle detection  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Create a singly linked-list representation and implement cycle detection using Floyd's tortoise-and-hare algorithm. If a cycle exists, return the node where the cycle begins and the cycle length. Also provide a safe constructor for test fixtures that can create cyclic structures.

## Objectives

By completing this challenge, you should be able to:

- Define a node structure with a next reference.
- Detect whether a cycle exists in O(n) time and O(1) auxiliary space.
- Find the cycle entry and its length.
- Test empty lists, one node, self-cycle, cycle at head and cycle in the middle.
- Avoid infinite traversal in diagnostic code.

## Lessons to learn

- Understand pointer/reference-based structures.
- Learn Floyd's cycle detection.
- Distinguish node identity from node value.
- Recognize ownership and aliasing challenges in linked structures.

## Language-specific learning lenses

Rust: explore `Box`, `Rc<RefCell<_>>` or arena/index-based representations; explain trade-offs and avoid unsafe code for the baseline.
Go: practise pointers, structs, identity comparisons and garbage-collected cyclic references.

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
