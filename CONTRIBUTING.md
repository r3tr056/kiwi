# Contributing to Kiwi

Thank you for your interest in contributing to Kiwi! We welcome contributions from everyone.

## Code of Conduct

By participating in this project, you agree to maintain a respectful and inclusive environment for all contributors.

## How to Contribute

### Reporting Bugs

If you find a bug, please create an issue with:

1. **Clear title**: Describe the issue concisely
2. **Steps to reproduce**: Detailed steps to replicate the bug
3. **Expected behavior**: What should happen
4. **Actual behavior**: What actually happens
5. **Environment**: Python version, OS, Kiwi version
6. **Code sample**: Minimal code to reproduce the issue

Example:

```markdown
**Title**: Template with nested loops renders incorrectly

**Steps**:
1. Create template with nested for loops
2. Render with nested list data
3. Output is malformed

**Expected**: Properly nested HTML output
**Actual**: Loops interfere with each other

**Environment**:
- Python 3.11
- Kiwi 0.1.0
- Ubuntu 22.04

**Code**:
\```python
template = Template("{% for row in matrix %}{% for cell in row %}{{ cell }}{% endfor %}{% endfor %}")
\```
```

### Suggesting Features

We love feature suggestions! Please create an issue with:

1. **Use case**: Why is this feature needed?
2. **Proposed solution**: How should it work?
3. **Alternatives**: Other approaches you've considered
4. **Examples**: Code examples showing the feature in use

### Submitting Pull Requests

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/my-feature`
3. **Make your changes**
4. **Add tests**: Ensure your changes are tested
5. **Run tests**: `cargo test`
6. **Update documentation**: If adding features
7. **Commit**: Use clear commit messages
8. **Push**: `git push origin feature/my-feature`
9. **Create PR**: Open a pull request with description

#### Commit Message Guidelines

- Use present tense: "Add feature" not "Added feature"
- Be concise but descriptive
- Reference issues: "Fix #123: Resolve template parsing error"

Examples:
- `Add support for macro definitions`
- `Fix: Correct loop variable scoping`
- `Docs: Update Django integration guide`
- `Test: Add tests for filter chaining`

## Development Setup

### Prerequisites

- Rust 1.70+ (install from https://rustup.rs/)
- Python 3.8+
- Maturin (`pip install maturin`)

### Setup

```bash
# Clone your fork
git clone https://github.com/YOUR_USERNAME/kiwi.git
cd kiwi

# Create virtual environment (optional but recommended)
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate

# Install development dependencies
pip install maturin pytest

# Build in development mode
maturin develop --features python

# Run tests
cargo test          # Rust tests
pytest tests/       # Python tests (if you add them)
```

### Project Structure

```
kiwi/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── ast.rs              # Abstract Syntax Tree definitions
│   ├── templ_lexer.rs      # Template tokenization
│   ├── expr_lexer.rs       # Expression tokenization
│   ├── expr_parser.rs      # Expression parsing
│   ├── stmt_parser.rs      # Statement parsing
│   ├── runtime.rs          # Template execution engine
│   ├── value.rs            # Runtime value types
│   ├── filters.rs          # Built-in filters
│   ├── tests.rs            # Built-in tests
│   ├── python.rs           # Python bindings
│   └── error.rs            # Error types
├── kiwi_templates/
│   ├── __init__.py         # Python package
│   └── django.py           # Django backend
├── tests/
│   └── django_integration_tests.rs  # Integration tests
├── docs/
│   ├── API.md              # API documentation
│   └── DJANGO.md           # Django guide
├── Cargo.toml              # Rust dependencies
└── pyproject.toml          # Python package config
```

## Coding Standards

### Rust Code

- Follow Rust standard style (`cargo fmt`)
- Run Clippy: `cargo clippy`
- Add documentation comments for public APIs
- Write tests for new features

Example:

```rust
/// Applies a filter to a value with given arguments.
///
/// # Arguments
/// * `name` - Filter name
/// * `args` - Filter arguments (first is the value to filter)
/// * `kwargs` - Named arguments
///
/// # Returns
/// The filtered value or an error
///
/// # Example
/// ```
/// let result = apply_filter("upper", &[Value::String("hello".into())], &HashMap::new())?;
/// assert_eq!(result, Value::String("HELLO".into()));
/// ```
pub fn apply_filter(
    name: &str,
    args: &[Value],
    kwargs: &HashMap<String, Value>,
) -> Result<Value, RuntimeError> {
    // Implementation
}
```

### Python Code

- Follow PEP 8
- Use type hints
- Add docstrings for public APIs
- Write tests using pytest

Example:

```python
def render_template(
    name: str,
    context: Optional[Dict[str, Any]] = None
) -> str:
    """
    Render a template by name with the given context.

    Args:
        name: Template identifier
        context: Dictionary of variables for rendering

    Returns:
        Rendered template output

    Raises:
        RuntimeError: If template not found or rendering fails

    Example:
        >>> env = Environment()
        >>> env.add_template("greet", "Hello, {{ name }}!")
        >>> env.render_template("greet", {"name": "World"})
        'Hello, World!'
    """
    # Implementation
```

## Testing

### Writing Tests

Add tests in the appropriate location:

**Rust Unit Tests** (`src/*.rs`):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_upper() {
        let result = filter_upper(&[Value::String("hello".to_string())], &HashMap::new());
        assert_eq!(result.unwrap(), Value::String("HELLO".to_string()));
    }
}
```

**Rust Integration Tests** (`tests/*.rs`):
```rust
#[test]
fn test_complete_template_rendering() {
    let mut engine = Engine::new();
    engine.add_template("test".to_string(), "{{ x + y }}").unwrap();
    
    let mut context = Context::new();
    context.set("x".to_string(), Value::Int(5));
    context.set("y".to_string(), Value::Int(3));
    
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "8");
}
```

### Running Tests

```bash
# Run all Rust tests
cargo test

# Run specific test
cargo test test_filter_upper

# Run tests with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test django_integration_tests
```

## Documentation

### Updating Documentation

When adding features, update:

1. **API Reference** (`docs/API.md`): Document public Python APIs
2. **Django Guide** (`docs/DJANGO.md`): Add Django-specific examples
3. **README** (`README.md`): Update feature list if significant
4. **Code Comments**: Add inline documentation

### Documentation Style

- Use clear, concise language
- Provide code examples
- Explain why, not just what
- Include common pitfalls and solutions

## Review Process

1. **Automated checks**: CI runs tests and linters
2. **Code review**: Maintainers review your code
3. **Feedback**: Address review comments
4. **Approval**: Once approved, PR is merged
5. **Thank you**: Your contribution is appreciated!

## Release Process

(For maintainers)

1. Update version in `Cargo.toml` and `pyproject.toml`
2. Update `CHANGELOG.md`
3. Tag release: `git tag v0.x.0`
4. Push tag: `git push origin v0.x.0`
5. Build wheels: `maturin build --release --features python`
6. Publish to PyPI: `maturin publish`

## Getting Help

- **Questions**: Open a discussion on GitHub
- **Chat**: Join our community (link TBD)
- **Email**: Reach out to maintainers

## Recognition

Contributors are recognized in:
- GitHub contributors page
- Release notes
- Special thanks in README (for significant contributions)

Thank you for making Kiwi better! 🥝
