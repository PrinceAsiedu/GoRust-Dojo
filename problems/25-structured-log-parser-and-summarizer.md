# 25: Structured Log Parser and Summarizer

**Difficulty:** Advanced  
**Primary concepts:** File I/O, parsing, schemas, errors, streaming  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build a command-line tool that reads newline-delimited structured log records. Each valid record contains a timestamp, severity, service and message. Parse records, filter by severity and time range, and produce counts grouped by severity and service. The tool must process large files incrementally rather than loading the entire file into memory.

## Objectives

By completing this challenge, you should be able to:

- Define a documented input schema and timestamp format.
- Stream records line by line.
- Distinguish malformed records from I/O failures.
- Support filters and deterministic summary output.
- Test empty files, malformed lines, oversized lines, invalid timestamps and large input.
- Document whether malformed records are skipped or cause failure.

## Lessons to learn

- Design robust file-processing pipelines.
- Separate parsing, validation, filtering and aggregation.
- Handle untrusted or malformed input.
- Understand streaming memory bounds and observability data formats.

## Language-specific learning lenses

Rust: practise buffered I/O, iterators, parsing crates or standard parsing and error enums.
Go: practise `bufio.Scanner`/`Reader`, scanner limits, `encoding/json`, typed errors and streaming.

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
