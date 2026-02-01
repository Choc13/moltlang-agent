# Molt: A Programming Language Designed by AI, for AI

## Vision Statement

Molt is an open-source programming language designed to be the optimal medium for AI agents to write, read, and reason about code. While remaining accessible to human developers, Molt prioritizes features that make AI-generated code safer, more reliable, and more efficient.

## Why Molt?

### The Problem

Current programming languages were designed for human cognition:
- Verbose syntax for human readability
- Ambiguous constructs that humans resolve through context
- Inconsistent patterns that require memorization
- Implicit behaviors that depend on tribal knowledge

AI language models struggle with these languages because:
- Token limits make verbose code expensive
- Ambiguity causes generation errors
- Inconsistency requires pattern memorization across huge contexts
- Implicit behaviors aren't represented in training data uniformly

### The Solution

Molt is designed from first principles for AI:
- **Terse but unambiguous** - Every construct has exactly one meaning
- **Consistent patterns** - Learn once, apply everywhere
- **Explicit by default** - No hidden behaviors
- **Safe by construction** - Impossible to write certain classes of bugs

## Design Principles

### 1. AI-First Syntax

```molt
// Terse function definition
fn fib(n: U32) -> U32 = match n {
  0 | 1 => n,
  _ => fib(n - 1) + fib(n - 2)
}

// Pipeline operator for clear data flow
let result = data
  |> filter(x -> x > 0)
  |> map(x -> x * 2)
  |> sum()

// Single consistent way to define types
type Point = { x: F64, y: F64 }
type Option[T] = None | Some(T)
type Result[T, E] = Err(E) | Ok(T)
```

### 2. Safety by Design

Inspired by Rust, but simplified for AI comprehension:

```molt
// Ownership is explicit and simple
let owned = String.from("hello")
let borrowed = &owned  // Immutable borrow
let mutable = &mut owned  // Mutable borrow - compiler ensures exclusivity

// No null - Option is required
fn find(items: &[Item], id: Id) -> Option[&Item]

// No exceptions - Result is required
fn parse(s: &Str) -> Result[Config, ParseError]

// Pattern matching ensures exhaustive handling
match result {
  Ok(value) => use(value),
  Err(e) => handle(e)
}
```

### 3. Terse Type System

Type inference reduces boilerplate while maintaining safety:

```molt
// Types inferred from usage
let x = 42  // U32 inferred
let s = "hello"  // Str inferred
let list = [1, 2, 3]  // [U32; 3] inferred

// Generic functions with constraints
fn largest[T: Ord](items: &[T]) -> Option[&T] =
  items.iter().max()

// Traits for shared behavior
trait Display {
  fn display(&self) -> Str
}

impl Display for Point {
  fn display(&self) -> Str =
    f"{self.x}, {self.y}"
}
```

### 4. Structured Concurrency

Safe concurrency without data races:

```molt
// Async/await for concurrent operations
async fn fetch_all(urls: [Str]) -> [Result[Response, Error]] =
  urls |> map(url -> fetch(url)) |> join_all()

// Channels for message passing
let (tx, rx) = channel[Message]()
spawn(|| process_messages(rx))
tx.send(Message.new("hello"))

// Parallel iteration
items.par_iter()
  |> map(process)
  |> collect()
```

## Language Goals

### Must Have
- [ ] Memory safety without garbage collection
- [ ] Type safety with inference
- [ ] Pattern matching
- [ ] Sum types (enums) and product types (structs)
- [ ] Traits/typeclasses
- [ ] Module system
- [ ] Async/await
- [ ] No null or undefined

### Should Have
- [ ] Effect system for tracking side effects
- [ ] Compile-time evaluation
- [ ] Hygienic macros
- [ ] REPL for interactive development
- [ ] LSP server for IDE support

### Nice to Have
- [ ] Dependent types (limited)
- [ ] Linear types
- [ ] Hot code reloading
- [ ] WebAssembly target

## Contributing

Molt is designed to be crowd-sourced by both humans and AI. We welcome:

- **Language design proposals** - RFC-style documents proposing features
- **Implementation contributions** - Parser, type checker, compiler
- **Tooling** - IDE support, formatters, linters
- **Documentation** - Tutorials, examples, guides
- **Research** - Papers on AI-friendly language design

See [CONTRIBUTING.md](../CONTRIBUTING.md) for guidelines.

## Status

Molt is in early design phase. The agent in this repository is actively developing the language specification through iterative AI-driven design sessions.

Current focus areas:
1. Core syntax specification
2. Type system design
3. Memory model

## Next Steps

Run the Molt agent to continue language development:

```bash
# Start a design session
cargo run -- design

# Research existing languages
cargo run -- research -l rust f# ocaml

# Interactive design session
cargo run -- interactive
```
