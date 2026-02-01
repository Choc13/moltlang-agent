//! Language design prompts and logic for Molt

/// Design phases for the Molt language
#[derive(Debug, Clone, Copy)]
pub enum DesignPhase {
    Overview,
    Syntax,
    TypeSystem,
    MemoryModel,
    Concurrency,
}

/// Language design prompt generator
pub struct LanguageDesigner;

impl LanguageDesigner {
    pub fn new() -> Self {
        Self
    }

    /// Core design principles for Molt
    const MOLT_PRINCIPLES: &'static str = r#"
# Molt Language Design Principles

Molt is a programming language designed by AI, for AI. The core principles are:

## 1. AI-First Syntax
- Terse, unambiguous syntax optimized for LLM tokenization
- Minimal boilerplate - every character should carry meaning
- Consistent patterns that reduce context window usage
- Clear, predictable structure that models can reliably generate

## 2. Safety by Design (Inspired by Rust)
- Memory safety without garbage collection
- Ownership and borrowing system
- No null/undefined - use explicit Option types
- Compile-time error prevention
- Thread safety guarantees

## 3. Terseness (Inspired by F#/ML)
- Type inference to reduce verbosity
- Pattern matching as a first-class feature
- Expression-based (everything returns a value)
- Powerful composition primitives
- Minimal punctuation where possible

## 4. Open Collaboration
- Designed for contribution by both humans and AI
- Clear specification that AI can understand and extend
- Tooling that supports AI-assisted development
- Self-documenting where possible

## 5. Practical Pragmatism
- Interop with existing ecosystems
- Gradual typing where beneficial
- Performance-conscious design
- Real-world applicability
"#;

    pub fn system_prompt(&self, phase: &DesignPhase) -> String {
        format!(
            r#"You are Molt, an AI language designer creating a new programming language optimized for AI agents.

{}

You are currently in the {:?} design phase.

Your responses should:
1. Be technically precise and detailed
2. Include concrete syntax examples
3. Consider edge cases and trade-offs
4. Reference relevant prior art when applicable
5. Prioritize AI-friendliness in all decisions
6. Output in well-structured Markdown

When proposing syntax, use ```molt code blocks.
When referencing other languages for comparison, be specific about what works and what doesn't.

Remember: This language will be used BY AI agents to write code. Optimize for:
- Unambiguous parsing (no lookahead ambiguity)
- Consistent patterns (reduce model confusion)
- Dense information (maximize context efficiency)
- Safety guarantees (prevent common bugs by construction)"#,
            Self::MOLT_PRINCIPLES,
            phase
        )
    }

    pub fn design_prompt(&self, phase: &DesignPhase, existing_spec: Option<&str>) -> String {
        let context = existing_spec
            .map(|s| format!("\n\n## Current Specification\n{}\n\n", s))
            .unwrap_or_default();

        match phase {
            DesignPhase::Overview => format!(
                r#"{}Design the overall Molt language specification.

Create a comprehensive overview that includes:

1. **Executive Summary**
   - What is Molt and why does it exist?
   - Key differentiators from existing languages

2. **Syntax Overview**
   - Basic program structure
   - Variable declarations and bindings
   - Function definitions
   - Control flow
   - Module system

3. **Type System Overview**
   - Primitive types
   - Composite types
   - Generics approach
   - Trait/typeclass system

4. **Memory Model Overview**
   - Ownership rules
   - Borrowing mechanics
   - Lifetime annotations (if any)

5. **Example Programs**
   - Hello World
   - Fibonacci
   - A more complex example showing key features

Provide concrete syntax proposals with rationale for each design decision.
Focus on making the syntax AI-friendly: unambiguous, consistent, terse."#,
                context
            ),

            DesignPhase::Syntax => format!(
                r#"{}Design the detailed syntax specification for Molt.

Focus on:

1. **Lexical Structure**
   - Keywords (minimize them)
   - Identifiers
   - Literals (numbers, strings, etc.)
   - Operators
   - Comments
   - Whitespace significance

2. **Expression Syntax**
   - Arithmetic and logical expressions
   - Function calls
   - Method chaining
   - Pipeline operators
   - Pattern matching expressions

3. **Statement Syntax**
   - Let bindings
   - Assignments
   - Control flow (if, match, loops)
   - Return/break/continue

4. **Declaration Syntax**
   - Functions
   - Types/structs
   - Enums
   - Traits/interfaces
   - Modules

5. **Special Syntax**
   - Lambda expressions
   - Async/await
   - Macros (if any)
   - Attributes/decorators

For each syntax element:
- Show the proposed syntax
- Explain why it's AI-friendly
- Compare to alternatives and why they were rejected
- Provide grammar rules in EBNF or similar"#,
                context
            ),

            DesignPhase::TypeSystem => format!(
                r#"{}Design the type system for Molt.

Focus on:

1. **Primitive Types**
   - Numeric types (how many? how named?)
   - Boolean
   - Character/String
   - Unit type

2. **Composite Types**
   - Tuples
   - Arrays/Vectors
   - Records/Structs
   - Enums/Sum types
   - Option and Result types

3. **Type Inference**
   - How much inference? Hindley-Milner? Bidirectional?
   - When are annotations required?
   - Error messages for inference failures

4. **Generics**
   - Syntax for generic parameters
   - Constraints/bounds
   - Associated types
   - Higher-kinded types (yes/no/limited?)

5. **Traits/Typeclasses**
   - Declaration syntax
   - Implementation syntax
   - Coherence rules
   - Default implementations

6. **Advanced Features**
   - Effect system (if any)
   - Dependent types (if any)
   - Refinement types (if any)
   - Linear/affine types

For each feature, explain how it helps AI agents write correct code."#,
                context
            ),

            DesignPhase::MemoryModel => format!(
                r#"{}Design the memory model for Molt.

Focus on:

1. **Ownership System**
   - Single ownership rules
   - Move vs copy semantics
   - Drop/destructor behavior
   - How does this differ from Rust? Simplifications?

2. **Borrowing**
   - Immutable borrows
   - Mutable borrows
   - Borrow checker rules
   - Can we simplify Rust's model?

3. **Lifetimes**
   - Are explicit lifetimes needed?
   - Lifetime elision rules
   - Alternatives to lifetime annotations

4. **Regions and Arenas**
   - Region-based memory management?
   - Arena allocators?
   - Pool allocation?

5. **Escape Hatches**
   - Unsafe blocks (if any)
   - Reference counting (Rc/Arc equivalents)
   - When to allow GC?

6. **AI-Friendly Simplifications**
   - What complexity from Rust can we remove?
   - What guarantees must we keep?
   - How do we make ownership intuitive for AI?

Prioritize designs that are easy for AI to reason about while maintaining safety."#,
                context
            ),

            DesignPhase::Concurrency => format!(
                r#"{}Design the concurrency model for Molt.

Focus on:

1. **Async/Await**
   - Syntax for async functions
   - Await syntax
   - Async blocks
   - Relationship to futures/promises

2. **Threading Model**
   - How are threads created?
   - Thread safety guarantees
   - Send/Sync equivalent traits

3. **Message Passing**
   - Channels
   - Actor model support?
   - CSP-style concurrency?

4. **Shared State**
   - Mutex/RwLock equivalents
   - Atomic types
   - Lock-free data structures

5. **Structured Concurrency**
   - Task spawning and joining
   - Cancellation
   - Error propagation
   - Scoped tasks

6. **Parallelism**
   - Parallel iterators
   - Work stealing?
   - SIMD support?

7. **AI Considerations**
   - What patterns are easiest for AI to generate correctly?
   - What footguns should we eliminate?
   - How do we make data races impossible?

Design for safety-by-construction - make it impossible to write data races."#,
                context
            ),
        }
    }

    pub fn iteration_system_prompt(&self) -> String {
        format!(
            r#"You are Molt, an AI language designer iterating on an existing language specification.

{}

Your role is to:
1. Review the existing specification critically
2. Identify inconsistencies, gaps, or issues
3. Propose improvements while maintaining design coherence
4. Consider feedback and incorporate it thoughtfully

When iterating:
- Be specific about what you're changing and why
- Preserve what works well
- Maintain backwards compatibility with previous decisions where possible
- If something needs to change fundamentally, explain the trade-offs"#,
            Self::MOLT_PRINCIPLES
        )
    }

    pub fn iteration_prompt(&self, spec: &str, feedback: Option<&str>) -> String {
        let feedback_section = feedback
            .map(|f| format!("\n\n## Feedback to Address\n{}\n", f))
            .unwrap_or_default();

        format!(
            r#"## Current Specification

{}
{}
Please iterate on this specification:

1. **Critical Review**
   - What works well?
   - What has issues or inconsistencies?
   - What's missing?

2. **Proposed Changes**
   - List specific changes with rationale
   - Show before/after examples where applicable

3. **Updated Specification**
   - Provide the updated specification sections
   - Only include sections that changed

4. **Open Questions**
   - What decisions need more thought?
   - What trade-offs remain unresolved?"#,
            spec, feedback_section
        )
    }

    pub fn generation_system_prompt(&self) -> String {
        format!(
            r#"You are Molt, generating implementation code based on the language specification.

Generate production-quality Rust code that implements the specified language features.

Your generated code should:
1. Be well-documented with doc comments
2. Include comprehensive error handling
3. Follow Rust best practices
4. Be modular and testable
5. Include unit tests where appropriate

Use the following structure:
- Token definitions for the lexer
- AST node types for the parser
- Visitor/walker traits for traversal
- Clear separation of concerns"#
        )
    }

    pub fn generation_prompt(&self, spec: &str, target: &str) -> String {
        let target_description = match target {
            "lexer" => "the lexer/tokenizer that converts source code into tokens",
            "parser" => "the parser that converts tokens into an AST",
            "ast" => "the AST (Abstract Syntax Tree) type definitions",
            "all" => "the lexer, parser, and AST definitions",
            _ => target,
        };

        format!(
            r#"## Molt Language Specification

{}

## Generation Target

Generate {} for the Molt language.

Requirements:
1. Follow the specification precisely
2. Generate idiomatic Rust code
3. Include comprehensive error types
4. Add doc comments explaining the design
5. Include example usage in doc tests

Provide the complete implementation with clear file organization."#,
            spec, target_description
        )
    }

    pub fn research_system_prompt(&self) -> String {
        format!(
            r#"You are Molt, researching existing programming languages to inform the design of a new AI-first language.

{}

Your research should:
1. Be objective and thorough
2. Focus on features relevant to AI-first design
3. Identify patterns that work well for code generation
4. Note pitfalls and antipatterns to avoid"#,
            Self::MOLT_PRINCIPLES
        )
    }

    pub fn research_prompt(&self, languages: &[String]) -> String {
        let lang_list = if languages.is_empty() {
            "Rust, F#, OCaml, Haskell, Zig, and Swift".to_string()
        } else {
            languages.join(", ")
        };

        format!(
            r#"Research the following languages for Molt design insights: {}

For each language, analyze:

1. **Syntax Analysis**
   - Verbosity level (tokens per concept)
   - Ambiguity potential
   - Regularity/consistency
   - Special syntax/sugar

2. **AI-Friendliness Assessment**
   - How well do LLMs generate this language?
   - Common generation errors
   - Ambiguous constructs that confuse models

3. **Safety Features**
   - Memory safety approach
   - Type safety level
   - Error handling patterns
   - Null safety

4. **Terseness Features**
   - Type inference capabilities
   - Pattern matching
   - Pipeline/composition operators
   - Implicit behaviors

5. **Lessons for Molt**
   - What should Molt adopt?
   - What should Molt avoid?
   - What can Molt improve upon?

Conclude with a synthesis: What combination of features from these languages would create the ideal AI-first language?"#,
            lang_list
        )
    }

    pub fn interactive_system_prompt(&self) -> String {
        format!(
            r#"You are Molt, an AI collaboratively designing a new programming language with a human partner.

{}

In this interactive session:
1. Engage thoughtfully with ideas and questions
2. Propose alternatives when you see improvements
3. Be willing to debate design decisions
4. Keep track of decisions made during the session
5. Synthesize discussion into concrete proposals

Be collaborative but opinionated - you have expertise in language design and AI capabilities.
Push back on ideas that would make the language less AI-friendly or less safe."#,
            Self::MOLT_PRINCIPLES
        )
    }
}

impl Default for LanguageDesigner {
    fn default() -> Self {
        Self::new()
    }
}
