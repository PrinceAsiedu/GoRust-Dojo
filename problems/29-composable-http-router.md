# 29: Composable HTTP Router

**Difficulty:** Advanced  
**Primary concepts:** HTTP, routing, middleware, interfaces, testing  
**Estimated implementation time:** 2 hours per language (time-box the stretch goals).

## Problem

Build a small HTTP router supporting method-aware routes, path parameters such as `/users/{id}`, query strings, not-found responses and method-not-allowed responses. Add composable middleware for request logging and request IDs. Use the language's standard HTTP ecosystem where practical, but implement the routing logic yourself.

## Objectives

By completing this challenge, you should be able to:

- Register routes with HTTP methods and handlers.
- Match literal and parameterized path segments.
- Extract path parameters into request context/state.
- Distinguish 404 from 405.
- Implement middleware composition.
- Test routing precedence, malformed paths, query strings, methods and middleware order.
- Avoid implementing a full production web framework.

## Lessons to learn

- Understand request routing and middleware pipelines.
- Separate route matching from handler execution.
- Use interfaces/traits and dependency injection appropriately.
- Test HTTP behaviour without requiring a live external server.

## Language-specific learning lenses

Rust: practise traits, handler abstractions, ownership across request lifetimes and a standard ecosystem such as `http`/`hyper` or a minimal framework.
Go: practise `net/http`, `http.Handler`, `ServeMux` as a comparison and middleware wrappers.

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
