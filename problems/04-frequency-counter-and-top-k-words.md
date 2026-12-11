# 04: Frequency Counter and Top-K Words

**Difficulty:** Beginner–Intermediate  
**Primary concepts:** Maps, sorting, tokenization, deterministic output  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Implement a text-analysis tool that tokenizes input text, counts token frequencies and returns the `k` most frequent tokens.

Define tokenization rules: for the baseline, split on whitespace, trim surrounding punctuation, and normalize ASCII case. Sort results by descending frequency; break ties alphabetically so output is deterministic. Reject negative `k`; define behaviour for zero and values larger than the number of distinct tokens.

## Objectives

By completing this challenge, you should be able to:

- Implement tokenization, counting and ranking as distinct functions.
- Return token/count pairs.
- Make tie-breaking deterministic.
- Test repeated tokens, punctuation, mixed case, empty input, ties and edge values of `k`.
- Discuss whether a full sort or bounded top-k structure is appropriate.

## Lessons to learn

- Use hash maps for counting.
- Make output deterministic even when map iteration order is unspecified.
- Separate parsing from aggregation and ranking.
- Recognize how requirements affect algorithm choice.

## Language-specific learning lenses

Rust: practise `HashMap`, ownership of keys, sorting vectors and iterators.
Go: practise maps, structs, sorting with `sort`/`slices`, and deterministic tests.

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
