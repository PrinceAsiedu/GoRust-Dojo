# GoRust Dojo
## A deliberate engineering, systems-thinking and professional-brand programme

Welcome. This repository is the working curriculum for a 30-problem programme designed to strengthen practical software-engineering ability through **Rust and Go**, while producing a public, reviewable body of work.

This is not simply a streak challenge or a collection of copied solutions. The purpose is to practise engineering deliberately: understand a requirement, reason about a design, implement it, test it, analyse trade-offs, document decisions and communicate what was learned.

The 30 problem specifications are intentionally **language-independent**. They describe behaviour and engineering constraints rather than prescribing syntax. You can implement the same problems in Rust and Go now, then revisit them later in Python, TypeScript or another language without changing the core problem. Each problem file includes Rust- and Go-oriented learning lenses, but these are guidance rather than restrictions.

---

## 1. Programme outcomes

By the end of the programme, the intended outcomes are:

- A stronger foundation in programming, data structures and algorithms.
- Practical fluency with Rust's ownership model, borrowing, types, error handling and concurrency tools.
- Practical fluency with Go's simplicity, interfaces, explicit error handling, standard library and concurrency model.
- Better judgement about data structures, complexity, API design and maintainability.
- Experience with testing, benchmarking, file processing, HTTP, concurrency and resilience patterns.
- A public GitHub portfolio that shows process and reasoning, not merely final code.
- A repeatable habit of communicating technical learning clearly on LinkedIn.
- A clearer professional narrative around software engineering, systems, open source and software security.

The programme is a focused period of practice, not a promise of mastery. Use the work as evidence of learning and capability; do not describe a topic as mastered merely because one exercise is complete.

## 2. The four dimensions of each problem

Every daily problem is intended to exercise four dimensions:

1. **Correctness:** Does the implementation satisfy the stated behaviour and edge cases?
2. **Engineering quality:** Is the code understandable, maintainable and appropriately decomposed?
3. **Technical reasoning:** Can you explain the algorithm, complexity, constraints and trade-offs?
4. **Communication:** Can another engineer understand the problem, implementation and lessons from your documentation?

For the first 21 problems, the emphasis moves from fundamentals to algorithmic reasoning. The final nine problems introduce more practical systems and application-engineering concerns.

## 3. The 30-problem curriculum

| Problem | Main learning area |
|---|---|
| Configurable FizzBuzz Engine | Control flow, validation, reusable functions |
| Unicode-Aware Text Reverser | UTF-8, Unicode and string semantics |
| Palindrome Analyzer | Normalization and predicates |
| Frequency Counter and Top-K Words | Maps, sorting and deterministic output |
| Deduplicating Collection with Stable Order | Sets, ordering and generics |
| Second Distinct Maximum with Streaming Input | Single-pass algorithms and streaming |
| Anagram Groups | Canonicalization and grouping |
| Two-Sum with Multiple Results | Hash maps and pair enumeration |
| Bracket Expression Validator | Stacks and parsing |
| Binary Search Toolkit | Search invariants and boundaries |
| Merge Sorted Streams | Two pointers and streaming |
| Maximum Subarray with Range | Dynamic programming and state |
| First Unique Event in a Stream | Queues and frequency tracking |
| Interval Scheduler and Conflict Detector | Sorting and interval semantics |
| Fibonacci Strategy Benchmark | Recursion, memoization and benchmarking |
| Power Set Generator with Limits | Backtracking and combinatorics |
| Longest Unique-Character Window | Sliding window and Unicode indexing |
| Cycle Detection and Linked Structure Inspection | Pointers and linked structures |
| Binary Tree Level-Order Traversal | Trees, queues and BFS |
| Island Counter with Connectivity Options | Graph traversal |
| Coin Change with Reconstruction | Dynamic programming |
| Least Recently Used Cache | Data structures and invariants |
| Token-Bucket Rate Limiter | Time, state and concurrency |
| Concurrent Safe Counter and Aggregator | Synchronization and race conditions |
| Structured Log Parser and Summarizer | Streaming I/O and robust parsing |
| Priority-Based Task Scheduler | Heaps and task lifecycle |
| In-Memory Key-Value Store with TTL | Storage, expiration and concurrency |
| Resilient Retry Client | Backoff, cancellation and fault handling |
| Composable HTTP Router | HTTP, routing and middleware |
| Concurrent Job Queue with Graceful Shutdown | Workers, backpressure and lifecycle |

Open the corresponding file in `problems/` for the complete problem statement, objectives, lessons, requirements, language-specific guidance and review checklist.

## 4. Daily working method

The baseline commitment is four hours of implementation: two hours in Rust and two hours in Go. Add time for reading, testing, documentation, review and public communication as your schedule permits.

### Recommended sequence

1. **Read and restate the problem.** Write down inputs, outputs, assumptions, constraints and ambiguous points.
2. **Design before coding.** Identify the data structures, algorithm, error cases and expected complexity.
3. **Implement in the first language.** Follow the rotating language order described below.
4. **Test the implementation.** Include normal cases, boundaries, invalid inputs and failure paths.
5. **Implement in the second language.** Do not mechanically translate line by line; use idiomatic language features.
6. **Compare the designs.** Identify where Rust and Go lead to different APIs, safety guarantees or implementation choices.
7. **Document and commit.** Record the approach, complexity, tests, trade-offs and lessons learned.
8. **Share selectively.** Publish a useful technical insight when you have something substantive to say.

### Rotate the language order

Avoid always beginning with the same language. Use a rotation such as:

- D1: Rust, then Go
- D2: Go, then Rust
- D3: Rust, then Go
- D4: Go, then Rust

Continue alternating. The goal is to prevent one language from always benefiting from the first attempt at a problem.

### Time-boxing

Two hours per language is a target, not a reason to rush or conceal unfinished work. If a problem takes longer:

- Complete the smallest correct version first.
- Record what remains.
- Avoid copying a solution just to meet the daily target.
- Revisit the problem during a weekly review if the concept is important.

For advanced problems, it is acceptable to complete the core implementation first and leave optional extensions for later.

## 5. Repository structure

Current layout of this repository:

```text
.
├── README.md
├── manifest.json
├── problems/
│   ├── 01-configurable-fizzbuzz-engine.md
│   ├── 02-unicode-aware-text-reverser.md
│   └── ... (through 30)
├── notes/
│   └── 01-configurable-fizzbuzz-engine.md   # per-problem implementation notes
├── rust/
│   └── fizzbuzz/                             # problem 01 (Rust)
│       ├── Cargo.toml
│       ├── Cargo.lock
│       └── src/
│           ├── main.rs
│           └── fizzbuzz.rs
├── go/
│   └── fizzbuzz/                             # problem 01 (Go)
│       ├── go.mod
│       ├── main.go
│       └── fizzbuzz.go
└── .github/
    └── workflows/
```

As more problems are solved, add corresponding solution folders under `rust/` and `go/`, and a matching note under `notes/`.


Keep each language's build and test setup straightforward. For Rust, use Cargo. For Go, use Go modules and the standard `go test` workflow. Add dependencies only when they materially help solve the stated problem.

## 6. Documentation standard for each solution

For every problem, include a short solution README or notes file covering:

- Problem summary and assumptions.
- Chosen algorithm and data structures.
- Why the approach is appropriate.
- Time and space complexity.
- Important edge cases.
- Tests and how to run them.
- Language-specific design decisions.
- Limitations and possible improvements.

Do not write documentation that merely repeats the source code. Explain the reasoning behind the implementation.

## 7. Git and commit practices

Make commits meaningful and reviewable. Examples:

```text
docs(01): document configurable fizzbuzz requirements
feat(rust): implement configurable fizzbuzz engine
test(rust): cover rule ordering and invalid divisors
feat(go): implement configurable fizzbuzz engine
test(go): add table-driven fizzbuzz tests
docs(01): compare Rust and Go implementations
```

You do not need to create a fixed number of commits every day. Commit when you have a coherent change. Never manufacture empty or meaningless commits just to make a contribution graph look active.

Use branches when a change is substantial. Keep the default branch buildable where practical. Add automated tests with GitHub Actions once the project structure is established.

## 8. How to compare Rust and Go

The comparison should be thoughtful rather than a simplistic speed contest.

Look at:

- **Memory and ownership:** Rust ownership and borrowing versus Go's garbage-collected memory model.
- **Error handling:** Rust's `Result` and `Option` versus Go's explicit error returns.
- **Abstraction:** Rust traits and generics versus Go interfaces and generics.
- **Concurrency:** Rust threads, channels and synchronization primitives versus Go goroutines, channels and synchronization packages.
- **Standard library:** Which language provides a useful primitive, and when is a third-party dependency justified?
- **API design:** How do types, mutability and ownership influence the interface?
- **Testing:** How do the languages encourage table-driven tests, fixtures, benchmarks and race detection?

Do not assume one language is always better. Explain the constraints and trade-offs that make a choice appropriate.

## 9. Testing and quality expectations

At minimum:

- Test expected behaviour and edge cases.
- Test invalid input and error paths where relevant.
- Keep tests deterministic.
- Avoid relying on real sleeps for time-dependent tests; inject a clock or waiting abstraction.
- Use benchmarks for performance claims and describe the benchmark environment.
- For concurrent Go code, use the race detector where applicable.
- For Rust, use the type system and safe abstractions; do not introduce `unsafe` merely to make an exercise easier.
- Do not claim production readiness without the security, reliability and operational work that production use requires.

For problems involving Unicode, time, concurrency or cancellation, document the exact semantics. These areas are especially easy to implement incorrectly when assumptions remain implicit.

## 10. How to use this pack

1. Start with `problems/01-configurable-fizzbuzz-engine.md`.
2. Read the entire specification before coding.
3. Work in Rust and Go, alternating which language comes first each day.
4. Keep source code, tests and notes in your own repository.
5. Use the completion checklist in each problem file.
6. Review your work weekly.
7. Revisit the same language-independent problem set in Python or TypeScript in the future if you want to compare how those languages shape your design.

**Guiding principle: Do not just write code. Demonstrate engineering.**

Build carefully, test deliberately, explain your decisions and make the work useful to the next engineer who reads it.
