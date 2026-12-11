# 15: Fibonacci Strategy Benchmark

**Difficulty:** Intermediate  
**Primary concepts:** Recursion, memoization, iteration, benchmarking  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement Fibonacci using three strategies: naive recursion, memoization and iterative dynamic programming. Define the supported input range and prevent integer overflow. Benchmark the strategies over suitable input sizes without presenting benchmark results as universal truths.

## Objectives

By completing this challenge, you should be able to:

- Implement all three strategies.
- Return errors for unsupported inputs or use an explicitly documented big-integer type.
- Add correctness tests comparing strategies on safe values.
- Benchmark with repeated runs and explain measurement limitations.
- Explain time and space complexity for each approach.

## Lessons to learn

- Compare recursive, memoized and iterative computation.
- Understand overlapping subproblems.
- Treat numeric overflow as a correctness issue.
- Learn basic benchmarking discipline.

## Language-specific learning lenses

Rust: practise recursion, `Option`/`Result`, `criterion` or built-in benchmarking options, and integer types.
Go: practise recursion, maps for memoization, `testing.B` benchmarks and integer types.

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
