# 20: Island Counter with Connectivity Options

**Difficulty:** Intermediate–Advanced  
**Primary concepts:** Graphs, grids, DFS/BFS, visited state  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given a rectangular grid of land (`1`) and water (`0`), count connected islands. Support both four-directional and eight-directional connectivity as a configuration option. Do not mutate the caller's grid unless the API explicitly documents that behaviour.

## Objectives

By completing this challenge, you should be able to:

- Implement DFS and BFS variants.
- Validate that the grid is rectangular.
- Keep visited state separate from input.
- Test empty grids, all water, all land, diagonal-only connections and irregular input.
- Analyse time and space complexity.

## Lessons to learn

- Model a grid as an implicit graph.
- Understand connectivity definitions.
- Compare DFS and BFS.
- Make mutation and memory trade-offs explicit.

## Language-specific learning lenses

Rust: practise nested vectors/slices, visited matrices, recursion limits and `VecDeque`.
Go: practise slices of slices, visited matrices, iterative traversal and queue management.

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
