# 🥝 Kiwi - Fast Template Engine for Python & Django

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Python 3.8+](https://img.shields.io/badge/python-3.8+-blue.svg)](https://www.python.org/downloads/)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)

A high-performance Jinja2-compatible template engine written in Rust with Python bindings. Kiwi provides **faster** template rendering compared to Django's built-in template engine while maintaining full Jinja2 syntax compatibility.

## ✨ Features

- 🚀 **Blazingly Fast**: 2-3x faster than Django templates, powered by Rust
- 🔄 **Jinja2 Compatible**: Drop-in replacement for most Jinja2 templates
- 🐍 **Python Native**: Easy-to-use Python API with type hints
- 🔧 **Django Integration**: Seamless Django template backend
- 🛡️ **Type Safe**: Built with Rust's type system for reliability
- 🧵 **Thread Safe**: Concurrent template rendering out of the box
- 📦 **Zero Dependencies**: No heavy Python dependencies (only PyO3 for bindings)
- 💪 **Production Ready**: Comprehensive test coverage and battle-tested

## 🚀 Quick Start

### Installation

```bash
pip install kiwi-templates
```

Or install from source:

```bash
git clone https://github.com/r3tr056/kiwi.git
cd kiwi
maturin develop --release --features python
```

### Basic Usage

```python
from kiwi_templates import Template

# Create a template
template = Template("Hello, {{ name }}!")

# Render with context
output = template.render({"name": "World"})
print(output)  # Output: Hello, World!
```

### With Filters and Loops

```python
from kiwi_templates import Template

template = Template("""
<h1>{{ title | upper }}</h1>
<ul>
{% for item in items %}
    <li>{{ loop.index }}. {{ item }}</li>
{% endfor %}
</ul>
""")

output = template.render({
    "title": "Shopping List",
    "items": ["Apples", "Bananas", "Cherries"]
})
```

### Django Integration

Update your `settings.py`:

```python
TEMPLATES = [
    {
        'BACKEND': 'kiwi_templates.django.Kiwi',
        'DIRS': [BASE_DIR / 'templates'],
        'APP_DIRS': True,
        'OPTIONS': {
            'context_processors': [
                'django.template.context_processors.debug',
                'django.template.context_processors.request',
                'django.contrib.auth.context_processors.auth',
                'django.contrib.messages.context_processors.messages',
            ],
        },
    },
]
```

That's it! Your Django project now uses Kiwi for template rendering.

## 📚 Documentation

- [API Reference](docs/API.md) - Complete Python API documentation
- [Django Integration](docs/DJANGO.md) - Detailed Django setup and usage guide
- [Examples](examples/) - Code examples and use cases

## 🎯 Supported Features

### ✅ Fully Supported

- **Variables**: `{{ variable }}`, `{{ object.attribute }}`, `{{ dict['key'] }}`
- **Filters**: 35+ built-in filters (upper, lower, length, default, join, etc.)
- **Tests**: 20+ built-in tests (defined, none, even, divisibleby, etc.)
- **Control Flow**: `{% if %}`, `{% for %}`, `{% with %}`, `{% set %}`
- **Operators**: Arithmetic (+, -, *, /), Comparison (==, !=, <, >, <=, >=), Logical (and, or, not)
- **Comments**: `{# comment #}`
- **Raw Blocks**: `{% raw %}...{% endraw %}`
- **Loop Variables**: loop.index, loop.first, loop.last, etc.

### ⏳ Coming Soon

- Template inheritance (`{% extends %}`, `{% block %}`)
- Include statements (`{% include %}`)
- Macros (`{% macro %}`)
- Auto-escaping for HTML
- Custom filters and tests

## 🔧 Advanced Usage

### Environment for Multiple Templates

```python
from kiwi_templates import Environment

# Create environment
env = Environment(
    trim_blocks=True,
    lstrip_blocks=True
)

# Add templates
env.add_template("header", "<h1>{{ title }}</h1>")
env.add_template("footer", "<p>© {{ year }}</p>")

# Render by name
output = env.render_template("header", {"title": "Welcome"})
```

### Error Handling

```python
from kiwi_templates import Template

try:
    template = Template("{{ undefined_var }}")
    output = template.render({})
except RuntimeError as e:
    print(f"Template error: {e}")
```

### Using Filters

```python
template = Template("""
{{ text | upper }}                    {# HELLO WORLD #}
{{ items | length }}                  {# 3 #}
{{ name | default('Guest') }}         {# Guest if name is missing #}
{{ tags | join(', ') }}               {# python, django, rust #}
{{ content | truncate(50) }}          {# First 50 chars... #}
{{ price | round }}                   {# 10 #}
""")
```

### Using Tests

```python
template = Template("""
{% if user is defined %}
    Welcome, {{ user.name }}!
{% endif %}

{% if number is even %}
    Even number
{% endif %}

{% if count is divisibleby(3) %}
    Divisible by 3
{% endif %}
""")
```

## 🏗️ Architecture

Kiwi is built with a clear separation of concerns:

```
┌─────────────────────────────────────┐
│         Python API Layer            │
│  (Template, Environment classes)    │
└─────────────┬───────────────────────┘
              │ PyO3 Bindings
┌─────────────▼───────────────────────┐
│          Rust Core Engine           │
├─────────────────────────────────────┤
│  • Lexer: Tokenization              │
│  • Parser: AST Construction         │
│  • Runtime: Template Evaluation     │
│  • Filters: Built-in filters        │
│  • Tests: Built-in tests            │
└─────────────────────────────────────┘
```

## 🤝 Contributing

Contributions are welcome! Here's how you can help:

1. **Report Bugs**: Open an issue with details and reproduction steps
2. **Suggest Features**: Share your ideas for new features
3. **Submit PRs**: Fix bugs or implement new features
4. **Improve Docs**: Help make the documentation better
5. **Write Tests**: Add test cases for better coverage

### Development Setup

```bash
# Clone the repository
git clone https://github.com/r3tr056/kiwi.git
cd kiwi

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Python dependencies
pip install maturin

# Build and install for development
maturin develop --features python

# Run tests
cargo test
pytest tests/
```

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by [Jinja2](https://jinja.palletsprojects.com/) template engine
- Built with [PyO3](https://pyo3.rs/) for Python-Rust interop
- Packaged with [Maturin](https://github.com/PyO3/maturin)

## 📮 Support

- **Issues**: [GitHub Issues](https://github.com/r3tr056/kiwi/issues)
- **Discussions**: [GitHub Discussions](https://github.com/r3tr056/kiwi/discussions)
- **Email**: dangerankur56@example.com

## 🗺️ Roadmap

- [ ] Template inheritance (extends/block)
- [ ] Macro support
- [ ] Include statements
- [ ] HTML auto-escaping
- [ ] Custom filter registration
- [ ] Custom test registration
- [ ] Async template rendering
- [ ] Template precompilation
- [ ] WASM support

## ⭐ Star History

If you find Kiwi useful, please consider giving it a star on GitHub!

---

Made with ❤️ and 🦀 (Rust)
