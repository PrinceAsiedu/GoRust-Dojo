# 02: Unicode-Aware Text Reverser

**Difficulty:** Beginner  
**Primary concepts:** Strings, Unicode, encoding, API design  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Create a text-reversal utility with two explicitly documented modes: byte reversal (for diagnostics only) and user-perceived character reversal by Unicode grapheme cluster.

The default operation must reverse grapheme clusters so that combining marks and multi-code-point emoji are not split into visibly broken fragments. If your chosen standard library does not provide grapheme segmentation, document and use a well-maintained dependency, or clearly state the limitation and implement a code-point mode as a separate operation.

## Objectives

By completing this challenge, you should be able to:

- Expose separate functions for byte, code-point (if supported), and grapheme-cluster reversal.
- Make the default mode safe for ordinary user-facing text.
- Preserve the exact input content, changing only cluster order.
- Test ASCII, accented characters, combining marks, emoji, empty strings and multi-word text.
- Document dependency choices and limitations.

## Lessons to learn

- Understand that UTF-8 bytes, Unicode scalar values and grapheme clusters are different units.
- Avoid assuming one character equals one byte.
- Make API semantics explicit.
- Learn when a dependency is preferable to a fragile hand-written Unicode algorithm.

## Language-specific learning lenses

Rust: practise `String`/`str`, UTF-8 boundaries, iterators and borrowing.
Go: practise UTF-8 strings, rune iteration, byte slices and the distinction between runes and grapheme clusters.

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
