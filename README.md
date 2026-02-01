# Molt Language Agent

An AI agent for designing and developing **Molt** - a programming language optimized for AI agents.

## What is Molt?

Molt is a programming language designed by AI, for AI. It combines:

- **Rust-like safety** - Memory safety without garbage collection
- **F#-like terseness** - Minimal syntax that maximizes signal-to-noise
- **AI-optimized design** - Unambiguous constructs that LLMs can reliably generate

See [spec/LANGUAGE_VISION.md](spec/LANGUAGE_VISION.md) for the full vision.

## Quick Start

### Prerequisites

- Rust toolchain (1.70+)
- Anthropic API key

### Installation

```bash
# Clone the repository
git clone https://github.com/Choc13/moltlang-agent.git
cd moltlang-agent

# Build the agent
cargo build --release

# Set your API key
export ANTHROPIC_API_KEY=your-key-here
```

### Running the Agent

```bash
# Start a design session (creates/updates language spec)
cargo run -- design

# Focus on specific aspects
cargo run -- design --focus syntax
cargo run -- design --focus types
cargo run -- design --focus memory
cargo run -- design --focus concurrency

# Research existing languages for inspiration
cargo run -- research -l rust f# ocaml haskell

# Interactive design session
cargo run -- interactive

# Iterate on existing specification
cargo run -- iterate spec/latest.md --feedback "add more examples"

# Generate implementation (lexer, parser, AST)
cargo run -- generate --target all

# Check current status
cargo run -- status
```

## Project Structure

```
moltlang-agent/
├── src/
│   ├── main.rs        # CLI entry point
│   ├── agent.rs       # Core agent logic
│   ├── api.rs         # Claude API client
│   ├── config.rs      # Configuration management
│   ├── design.rs      # Language design prompts
│   └── spec.rs        # Specification management
├── spec/              # Generated specifications
│   └── LANGUAGE_VISION.md
├── generated/         # Generated implementation code
├── Cargo.toml
└── README.md
```

## How It Works

The Molt agent uses Claude to iteratively design a programming language through several phases:

1. **Research** - Analyze existing languages (Rust, F#, OCaml, etc.) for insights
2. **Design** - Generate language specifications for different aspects
3. **Iterate** - Refine specifications based on feedback and consistency checks
4. **Generate** - Produce implementation artifacts (lexer, parser, AST)

Each session produces Markdown specifications in the `spec/` directory, building up a comprehensive language design over time.

## Design Philosophy

### Why AI-First?

Traditional languages optimize for human readability. Molt optimizes for:

- **Token efficiency** - Dense syntax uses fewer tokens
- **Unambiguous parsing** - No construct has multiple interpretations
- **Consistent patterns** - Same patterns apply everywhere
- **Explicit semantics** - No hidden behaviors to memorize

### Why Rust-Like Safety?

AI-generated code often contains bugs that humans would catch during review. By making certain bug classes impossible at the language level, we can trust AI-generated Molt code more.

### Why F#-Like Terseness?

LLMs have context limits. A language with less syntactic overhead lets models:
- Generate more functionality per prompt
- Maintain more context about existing code
- Produce more consistent output

## Contributing

Molt is designed to be crowdsourced by humans and AI alike. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

Areas where contributions are welcome:

- **Language design** - Propose features, syntax, semantics
- **Implementation** - Parser, type checker, compiler
- **Tooling** - Formatters, linters, IDE support
- **Documentation** - Tutorials, examples, guides
- **Research** - Studies on AI-friendly language design

## Configuration

Environment variables:

| Variable | Description | Default |
|----------|-------------|---------|
| `ANTHROPIC_API_KEY` | Claude API key | (required) |
| `MOLT_MODEL` | Claude model to use | `claude-sonnet-4-20250514` |
| `MOLT_SPEC_DIR` | Specification output directory | `spec` |
| `MOLT_GEN_DIR` | Generated code directory | `generated` |
| `MOLT_MAX_TOKENS` | Max tokens per API response | `4096` |

## License

MIT License - See [LICENSE](LICENSE)

## Status

Molt is in early design phase. The language specification is being actively developed through AI-driven design sessions. Expect breaking changes as the design evolves.

---

*Molt: Shedding the old paradigms, emerging optimized for AI.*
