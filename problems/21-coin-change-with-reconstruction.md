# 21: Coin Change with Reconstruction

**Difficulty:** Advanced  
**Primary concepts:** Dynamic programming, optimization, reconstruction  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Given coin denominations and a target amount, compute the minimum number of coins needed to make the amount. Return an explicit no-solution result when impossible. Also reconstruct one optimal combination. Assume unlimited use of each denomination and reject non-positive coin values.

## Objectives

By completing this challenge, you should be able to:

- Implement bottom-up dynamic programming.
- Reconstruct one optimal combination.
- Handle target zero, impossible amounts, duplicate denominations and invalid coins.
- Use a representation that cannot confuse unreachable states with valid counts.
- Explain complexity in terms of amount and number of denominations.

## Lessons to learn

- Define DP state, transition and base case.
- Reconstruct a solution from DP decisions.
- Represent unreachable states safely.
- Learn how input validation protects algorithm assumptions.

## Language-specific learning lenses

Rust: practise vectors of optional states, enums/results and ownership of reconstruction data.
Go: practise slices for DP tables, sentinel design and explicit result structs.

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
