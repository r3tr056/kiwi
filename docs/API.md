# Kiwi Template Engine API Reference

## Overview

Kiwi is a high-performance Jinja2-compatible template engine written in Rust with Python bindings. It provides significant performance improvements over traditional Python template engines while maintaining full compatibility with Jinja2 syntax.

## Python API

### Template Class

The `Template` class represents a compiled template that can be rendered with different contexts.

#### Constructor

```python
from kiwi_templates import Template

template = Template(source: str)
```

**Parameters:**
- `source` (str): The template source code

**Raises:**
- `ValueError`: If the template syntax is invalid

**Example:**
```python
from kiwi_templates import Template

template = Template("Hello, {{ name }}!")
result = template.render({"name": "World"})
print(result)  # Output: Hello, World!
```

#### Methods

##### `render(context: dict = None) -> str`

Renders the template with the given context.

**Parameters:**
- `context` (dict, optional): Dictionary of variables to use in template rendering

**Returns:**
- `str`: The rendered template output

**Raises:**
- `RuntimeError`: If template rendering fails

**Example:**
```python
template = Template("{{ items | length }} items")
output = template.render({"items": [1, 2, 3]})
print(output)  # Output: 3 items
```

### Environment Class

The `Environment` class manages multiple templates and provides configuration options.

#### Constructor

```python
from kiwi_templates import Environment

env = Environment(
    trim_blocks: bool = False,
    lstrip_blocks: bool = False,
    keep_trailing_newline: bool = False
)
```

**Parameters:**
- `trim_blocks` (bool): Remove first newline after template tags
- `lstrip_blocks` (bool): Strip leading whitespace from line before template tags
- `keep_trailing_newline` (bool): Preserve trailing newline in templates

**Example:**
```python
env = Environment(trim_blocks=True, lstrip_blocks=True)
```

#### Methods

##### `add_template(name: str, source: str) -> None`

Adds a template to the environment.

**Parameters:**
- `name` (str): Template identifier
- `source` (str): Template source code

**Raises:**
- `ValueError`: If template syntax is invalid

**Example:**
```python
env.add_template("greeting", "Hello, {{ name }}!")
```

##### `render_template(name: str, context: dict = None) -> str`

Renders a named template.

**Parameters:**
- `name` (str): Template identifier
- `context` (dict, optional): Context variables

**Returns:**
- `str`: Rendered output

**Raises:**
- `RuntimeError`: If template not found or rendering fails

**Example:**
```python
env.add_template("greeting", "Hello, {{ name }}!")
output = env.render_template("greeting", {"name": "Alice"})
```

##### `render_string(source: str, context: dict = None) -> str`

Renders a template string directly without storing it.

**Parameters:**
- `source` (str): Template source code
- `context` (dict, optional): Context variables

**Returns:**
- `str`: Rendered output

**Example:**
```python
output = env.render_string("{{ x + y }}", {"x": 5, "y": 3})
print(output)  # Output: 8
```

## Supported Jinja2 Features

### Variables

```jinja2
{{ variable }}
{{ object.attribute }}
{{ dictionary['key'] }}
{{ list[0] }}
```

### Filters

Kiwi supports 35+ built-in filters:

**String Filters:**
- `upper`, `lower`, `title`, `capitalize`
- `trim`, `truncate`, `wordcount`
- `replace(old, new)`, `striptags`
- `urlencode`

**List Filters:**
- `length`, `first`, `last`
- `join(sep)`, `sort`, `reverse`
- `unique`, `slice(start, end)`

**Numeric Filters:**
- `abs`, `int`, `float`, `round`
- `sum`, `min`, `max`

**Other Filters:**
- `default(value)`, `dictsort`
- `tojson`, `string`, `list`

**Example:**
```jinja2
{{ "hello world" | upper }}  {# HELLO WORLD #}
{{ items | length }}         {# 5 #}
{{ text | truncate(10) }}    {# Truncated... #}
```

### Tests

Use `is` keyword for tests:

- `defined`, `undefined`, `none`
- `even`, `odd`, `divisibleby(n)`
- `iterable`, `sequence`, `number`, `string`
- `boolean`, `true`, `false`
- `eq`, `ne`, `lt`, `le`, `gt`, `ge`
- `in`, `lower`, `upper`, `sameas`

**Example:**
```jinja2
{% if variable is defined %}
    Variable exists
{% endif %}

{% if number is even %}
    Even number
{% endif %}
```

### Control Structures

#### If Statement

```jinja2
{% if condition %}
    ...
{% elif other_condition %}
    ...
{% else %}
    ...
{% endif %}
```

#### For Loop

```jinja2
{% for item in items %}
    {{ item }}
{% endfor %}

{# With else clause #}
{% for item in items %}
    {{ item }}
{% else %}
    No items
{% endfor %}

{# Dictionary iteration #}
{% for key, value in dict %}
    {{ key }}: {{ value }}
{% endfor %}
```

**Loop Variables:**
- `loop.index`: 1-based iteration counter
- `loop.index0`: 0-based iteration counter
- `loop.first`: True on first iteration
- `loop.last`: True on last iteration
- `loop.length`: Total number of items

#### With Statement

```jinja2
{% with total = items | length %}
    Total items: {{ total }}
{% endwith %}
```

#### Set Statement

```jinja2
{% set variable = value %}
{% set x, y = [1, 2] %}
```

### Comments

```jinja2
{# This is a comment #}

{#
Multi-line
comment
#}
```

### Raw Blocks

```jinja2
{% raw %}
    {{ This won't be parsed }}
{% endraw %}
```

## Error Handling

Kiwi raises Python exceptions for errors:

```python
from kiwi_templates import Template

try:
    template = Template("{{ undefined_var }}")
    template.render({})
except RuntimeError as e:
    print(f"Template error: {e}")
```

## Performance Tips

1. **Reuse Templates**: Compile templates once and render multiple times
2. **Use Environment**: For multiple templates, use `Environment` class
3. **Minimize Context**: Pass only needed variables in context
4. **Enable trim_blocks**: Reduces output size and improves rendering speed

## Comparison with Jinja2

### Supported

✅ Variables and attribute access  
✅ Filters (35+ built-in)  
✅ Tests (20+ built-in)  
✅ Control structures (if/for/with/set)  
✅ Comments and raw blocks  
✅ Loop variables  
✅ String concatenation (~)  
✅ Arithmetic and comparison operators  

### Not Yet Implemented

⏳ Template inheritance (extends/block)  
⏳ Macros  
⏳ Include statements  
⏳ Auto-escaping  
⏳ Custom filters/tests  

## Type Conversions

Kiwi automatically converts between Python and template types:

| Python Type | Kiwi Type |
|-------------|-----------|
| None | Null |
| bool | Bool |
| int | Int |
| float | Float |
| str | String |
| list | List |
| dict | Object |

## Thread Safety

Kiwi's `Template` and `Environment` classes are thread-safe for rendering. You can safely render the same template from multiple threads simultaneously.
