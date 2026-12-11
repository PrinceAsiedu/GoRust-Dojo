# 07: Anagram Groups

**Difficulty:** Beginner–Intermediate  
**Primary concepts:** Canonicalization, maps, sorting, data modelling  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given a list of words, group words that are anagrams of one another. Return groups in deterministic order: groups ordered by their canonical key, and words within each group ordered alphabetically. Define the baseline as ASCII case-insensitive words; document how you would extend it for Unicode.

## Objectives

By completing this challenge, you should be able to:

- Create a canonical representation for each word.
- Group words using a map keyed by that representation.
- Produce deterministic output independent of map iteration.
- Test empty input, repeated words, mixed case, words with different lengths and words with no partner.
- Explain the complexity of your chosen canonicalization method.

## Lessons to learn

- Use canonical keys to group equivalent values.
- Separate grouping from output ordering.
- Understand determinism and map iteration.
- Consider the trade-offs between sorting characters and frequency signatures.

## Language-specific learning lenses

Rust: practise map entry APIs, vectors of strings, sorting and ownership.
Go: practise map values, slice sorting and composite key design.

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
