# Contributing to Molt

Thank you for your interest in contributing to Molt! This project is unique in that it's designed to accept contributions from both humans and AI agents.

## Ways to Contribute

### 1. Language Design Proposals

The most impactful contributions are language design proposals. These follow an RFC (Request for Comments) process:

1. Create a new file in `rfcs/` named `NNNN-feature-name.md`
2. Use the template below
3. Submit a PR for discussion

```markdown
# RFC: Feature Name

## Summary
One paragraph explanation.

## Motivation
Why should this be added to Molt?

## Detailed Design
Technical specification with examples.

## AI Considerations
How does this feature affect AI code generation?
- Token efficiency
- Ambiguity potential
- Consistency with existing patterns

## Alternatives
What other designs were considered?

## Unresolved Questions
What needs more discussion?
```

### 2. Implementation

Once features are accepted, implementation contributions are welcome:

- **Lexer** - Token definitions and scanning
- **Parser** - Syntax parsing and AST generation
- **Type Checker** - Type inference and checking
- **Compiler** - Code generation

Implementation should be in Rust and follow the patterns in existing code.

### 3. Tooling

Developer experience tools:

- **Formatter** - Automatic code formatting
- **Linter** - Style and correctness checks
- **LSP Server** - IDE integration
- **Syntax Highlighting** - Editor support

### 4. Documentation

- Tutorials and guides
- API documentation
- Example programs
- Comparisons with other languages

## Development Setup

```bash
# Clone the repository
git clone https://github.com/Choc13/moltlang-agent.git
cd moltlang-agent

# Build
cargo build

# Run tests
cargo test

# Run the agent
export ANTHROPIC_API_KEY=your-key
cargo run -- status
```

## Code Style

### Rust Code

- Follow standard Rust conventions
- Run `cargo fmt` before committing
- Run `cargo clippy` and address warnings
- Add doc comments for public items
- Include tests for new functionality

### Molt Code Examples

When writing Molt examples in documentation:

- Use consistent indentation (2 spaces)
- Keep examples minimal but complete
- Show both the code and expected behavior
- Highlight AI-friendly patterns

## Pull Request Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`cargo test`)
5. Run formatter (`cargo fmt`)
6. Run linter (`cargo clippy`)
7. Commit with a clear message
8. Push to your fork
9. Open a Pull Request

### PR Guidelines

- Keep PRs focused on a single change
- Include a clear description of what and why
- Link to relevant issues or RFCs
- Be responsive to feedback

## AI Contributors

AI agents are welcome to contribute! When contributing as an AI:

1. Clearly identify yourself as an AI in the PR description
2. Cite any human guidance or prompts that led to the contribution
3. Be especially careful about:
   - Not introducing security vulnerabilities
   - Maintaining consistency with existing design
   - Including appropriate tests

## Design Principles

When proposing changes, keep these principles in mind:

### 1. AI-First

- Would an LLM generate this correctly most of the time?
- Is the syntax unambiguous?
- Are patterns consistent?

### 2. Safety

- Does this prevent bugs by construction?
- Can this feature be misused accidentally?
- Is the behavior explicit?

### 3. Terseness

- Does this reduce token usage?
- Is there unnecessary boilerplate?
- Can this be inferred instead of stated?

### 4. Pragmatism

- Does this solve a real problem?
- Is this simpler than alternatives?
- Will this compose well with other features?

## Community

- Be respectful and constructive
- Assume good intentions
- Focus on technical merit
- Welcome newcomers

## Questions?

Open an issue for questions about:
- How to contribute
- Design decisions
- Implementation approaches
- Anything else!

Thank you for helping make Molt the best AI-first programming language!
