# Contributing to Oxidris

Thank you for your interest in contributing to Oxidris!

This is a **hobby project** focused on exploring statistical analysis and AI
techniques for Tetris. Practical utility and academic rigor are not primary
goals - the focus is on learning and experimentation.

This document provides guidelines for contributing to Oxidris, including how to
build the project, documentation standards, and contribution workflow.

* **Document type**: Reference
* **Purpose**: Guidelines for contributing to Oxidris project
* **Audience**: Human contributors (primary), AI assistants (reference)
* **When to read**: Before making your first contribution
* **Prerequisites**: None
* **Related documents**: [AGENTS.md](AGENTS.md) (for AI assistants),
  [README.md](README.md) (project overview)

## Getting Started

A local checkout lets you build and test Oxidris, play manually, and run the
included AI models.

### Prerequisites

* Rust (latest stable)
* Basic understanding of Tetris mechanics
* Familiarity with Git

### Building the Project

```console
# Clone the repository
git clone https://github.com/gifnksm/oxidris.git
cd oxidris

# Build
cargo build --release

# Run tests
cargo test

# Play the game
make play

# Auto-play with AI
make auto-play-aggro-km
```

## Project Structure

```text
oxidris/
├── crates/
│   ├── oxidris-engine/    # Tetris game engine
│   ├── oxidris-evaluator/ # AI evaluation system
│   ├── oxidris-training/  # Training system (GA, weights)
│   ├── oxidris-stats/     # Statistical analysis tools
│   └── oxidris-cli/       # Command-line interface
├── docs/
│   ├── architecture/      # Design documentation
│   ├── projects/          # Active project documentation
│   └── future-projects.md # Improvement proposals
├── models/ai/             # Trained AI models
└── data/                  # Generated datasets
```

## How to Contribute

Issues are the starting point for bug reports and proposals for larger changes.

### Reporting Issues

* Check existing issues first
* Provide clear description and reproduction steps
* Include relevant code snippets or error messages

### Suggesting Improvements

New improvement ideas are welcome! Before proposing:

1. Check `docs/future-projects.md` to see if it's already listed
2. Consider which system it affects (evaluator/training/engine)
3. Think about scope and feasibility

Proposals can be as simple as:

* What problem does it solve?
* What's the proposed approach?
* Estimated complexity (Small/Medium/Large)

### Code Contributions

Keep related changes together and run the checks for the files you change.

#### Before Starting

For non-trivial changes:

1. Open an issue to discuss the approach
2. Understand which system you're modifying
3. Read relevant architecture documentation

#### Types of Changes

**Markdown documentation** (`docs/` directory):

* Architecture documents, guides, project docs
* Lint with: `./scripts/lint docs --fix`

**Code changes** (`.rs` files, including rustdoc comments):

* Implementation, rustdoc comments, tests
* Lint with: `./scripts/lint rust --fix`

**Shell scripts** (`scripts/` directory, `*.sh`, `*.bash` files):

* Build scripts, linting tools, automation
* Lint with: `./scripts/lint shell --fix`

#### Development Workflow

1. **Fork and branch**

   ```console
   git checkout -b feature/your-feature-name
   ```

2. **Make changes**
   * Follow existing code style
   * Add tests for new functionality
   * Update documentation

3. **Lint locally**

   ```console
   # Lint and auto-fix Rust code issues
   ./scripts/lint rust --fix
   
   # Or just check without auto-fix (faster, uses cache)
   ./scripts/lint rust
   
   # Lint shell scripts
   ./scripts/lint shell --fix
   
   # Or run individual checks manually
   cargo test
   cargo clippy --fix --allow-dirty
   cargo fmt
   ```

4. **Commit**
   * Write clear commit messages
   * Reference issues if applicable
   * Keep commits focused

5. **Submit Pull Request**
   * Describe what changed and why
   * Link to related issues
   * Be open to feedback

### Documentation Contributions

Documentation improvements are highly valued!

* Fix typos, broken links, unclear explanations
* Add examples or clarifications
* Update outdated information

**Documentation structure:**

* `docs/architecture/` - System design (evaluator, training, engine)
* `docs/projects/` - Active project documentation
* `docs/future-projects.md` - Improvement proposals

When updating docs, keep each system's documentation in its proper location
(don't mix evaluator and training content, for example).

## Current Focus

**Active Project:** KM-Based Survival Feature Normalization

We're currently working on improving survival feature normalization using
Kaplan-Meier survival analysis. See `docs/projects/km-feature-transform/` for
details.

Contributions related to this project are especially welcome!

## Code Style

* Follow Rust conventions (use validation script or run rustfmt/clippy manually)
* Prefer clarity over cleverness
* Add comments for non-obvious logic
* Keep functions focused and small

## Documentation Style

Use Rustdoc for implementation details and Markdown for architecture and project
guidance.

### Linting Scripts

Before committing changes, run the appropriate linting script:

**Markdown documentation changes** (`docs/` directory, `*.md` files):

```console
# Check and auto-fix markdown documentation
./scripts/lint docs --fix

# Or just check without auto-fix
./scripts/lint docs
```

**What it does:**

* Checks for typos (with auto-fix when using --fix)
* Validates markdown style (with auto-fix when using --fix)
* Verifies metadata blocks
* Confirms document types
* Checks internal links
* Reports any changes made

**Code changes** (`.rs` files, including rustdoc comments):

```console
# Check and auto-fix Rust code
./scripts/lint rust --fix

# Or just check without auto-fix (faster, uses cache)
./scripts/lint rust
```

**What it does:**

* Checks for typos (with auto-fix when using --fix)
* Formats code with `cargo fmt` (when using --fix)
* Runs `cargo clippy --fix` for auto-fixable lints (when using --fix)
* Runs tests with `cargo test` (includes doctests)
* Reports any changes made

**Note:** Rustdoc comments are in `.rs` files, so updating them requires running
the code linter, not the docs linter.

**Shell script changes** (`scripts/` directory, `*.sh`, `*.bash` files):

```console
# Check and auto-fix shell scripts
./scripts/lint shell --fix

# Or just check without auto-fix
./scripts/lint shell
```

**What it does:**

* Checks with shellcheck (warnings/errors, cannot auto-fix)
* Formats with shfmt (with auto-fix when using --fix)
* Reports any changes made

**Check all:**

```console
# Check everything (docs + rust)
./scripts/lint

# Check and fix everything
./scripts/lint --fix
```

The `--fix` flag enables automatic fixes. Without it, the script only checks and
reports issues (faster for Rust code due to caching). Review changes with
`git diff` before committing.

**Exit codes:**

* `0` - All checks passed (changes may have been made)
* `1` - Errors found that could not be auto-fixed

**When checks fail:**

* Fix reported errors
* Warnings are acceptable but should be reviewed
* Re-run the script to confirm fixes

**Individual tools (if needed):**

```console
# Run only markdownlint
markdownlint .

# Fix auto-fixable markdown issues
markdownlint . --fix
```

**Configuration:** The project uses `.markdownlint.json` for linting rules and
`.markdownlintignore` to exclude build artifacts.

**Editor integration:** Consider using a Markdown linter plugin:

* VS Code:
  [markdownlint extension](https://marketplace.visualstudio.com/items?itemName=DavidAnson.vscode-markdownlint)
* Vim/Neovim: [ale](https://github.com/dense-analysis/ale) with markdownlint
* Other editors: Check for markdownlint integration

### Documentation Metadata

Each documentation file should include a metadata block immediately after the
title:

* **Document type**: `[Reference / How-to guide / Tutorial / Explanation]`
* **Purpose**: `[One-line description of what this document does]`
* **Audience**:
  `[Who should read this - AI assistants, contributors, users, etc.]`
* **When to read**: `[Specific situations when this document becomes relevant]`
* **Prerequisites**: `[What to read first, or "None"]`
* **Related documents**: `[Links to related documents with brief descriptions]`

Follow the metadata block with a one-paragraph summary of the document's
contents.

**Guidelines**:

* Keep "Purpose" to one line
* Be specific about "Audience" and "When to read"
* Link to prerequisites and related documents using relative paths
* Choose one document type based on the
  [Divio Documentation System](https://documentation.divio.com/):
  * **Reference**: Information-oriented (rules, APIs, specifications)
  * **How-to guide**: Problem-oriented (step-by-step instructions)
  * **Tutorial**: Learning-oriented (lessons for beginners)
  * **Explanation**: Understanding-oriented (concepts, design decisions)

**Example**:

```markdown
# Documentation Guidelines

This document defines where to place different types of documentation, how to
avoid duplication, and which files to update when making changes.

* **Document type**: Reference
* **Purpose**: Rules for organizing and maintaining Oxidris documentation
* **Audience**: AI assistants and human contributors
* **When to read**: Before creating, moving, or reorganizing documentation
* **Prerequisites**: Read [AGENTS.md](AGENTS.md) for project structure overview
* **Related documents**: [when-to-ask.md](docs/ai/when-to-ask.md) (when to ask
  about documentation changes)
```

## Design Philosophy

1. **Data-driven**: Use statistical analysis, not hand-tuned parameters
2. **Interpretable**: Keep transformations understandable
3. **Experimental**: Try new approaches, learn from results
4. **Simple first**: Start with simple solutions, add complexity only when
   needed

## Getting Help

* Read architecture documentation for system understanding
* Check existing issues and discussions
* Open an issue with your question

## License

This project is licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE] or
  <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT] or <http://opensource.org/licenses/MIT>)

at your option.

[LICENSE-APACHE]: LICENSE-APACHE
[LICENSE-MIT]: LICENSE-MIT

## Acknowledgments

This project is for learning and experimentation. Contributions of all sizes are
appreciated!
