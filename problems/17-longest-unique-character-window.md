# 17: Longest Unique-Character Window

**Difficulty:** Intermediate–Advanced  
**Primary concepts:** Sliding window, maps, Unicode policy  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Find the longest contiguous substring without repeated characters. Return the substring and its start/end positions. Define positions as byte offsets in the original UTF-8 input, and explain how that differs from character indices. For the baseline, uniqueness is based on Unicode code points; a stretch goal is grapheme-cluster uniqueness.

## Objectives

By completing this challenge, you should be able to:

- Implement an O(n) sliding-window solution.
- Return the selected substring and documented offsets.
- Define tie-breaking: choose the earliest maximum-length window.
- Test empty input, repeated characters, spaces, non-ASCII text and emoji.
- Explain the indexing model.

## Lessons to learn

- Learn sliding-window state maintenance.
- Understand byte offsets versus character positions.
- Avoid rescanning the entire current window.
- Make Unicode and indexing semantics explicit.

## Language-specific learning lenses

Rust: practise `char_indices`, maps and safe string slicing at valid boundaries.
Go: practise UTF-8 decoding, byte offsets, rune iteration and map-based last-seen positions.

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
