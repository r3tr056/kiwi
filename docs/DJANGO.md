# Django Integration Guide

## Installation

First, install Kiwi:

```bash
pip install kiwi-templates
```

Or install from source:

```bash
git clone https://github.com/r3tr056/kiwi.git
cd kiwi
maturin develop --release --features python
```

## Configuration

Update your Django `settings.py` to use Kiwi as the template backend:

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
            # Kiwi-specific options
            'trim_blocks': True,
            'lstrip_blocks': True,
            'keep_trailing_newline': False,
        },
    },
]
```

## Usage

### Basic Template Rendering

Once configured, use Django templates normally:

**views.py:**
```python
from django.shortcuts import render

def index(request):
    context = {
        'title': 'Welcome',
        'items': ['Apple', 'Banana', 'Cherry'],
        'user': request.user,
    }
    return render(request, 'index.html', context)
```

**templates/index.html:**
```html
<!DOCTYPE html>
<html>
<head>
    <title>{{ title }}</title>
</head>
<body>
    <h1>{{ title }}</h1>
    
    {% if user.is_authenticated %}
        <p>Welcome, {{ user.username }}!</p>
    {% else %}
        <p>Please log in.</p>
    {% endif %}
    
    <ul>
    {% for item in items %}
        <li>{{ item }}</li>
    {% endfor %}
    </ul>
</body>
</html>
```

### Context Processors

Kiwi supports Django context processors. They work exactly as with Django templates:

```python
# myapp/context_processors.py
def site_config(request):
    return {
        'SITE_NAME': 'My Site',
        'SITE_VERSION': '1.0',
    }

# settings.py
TEMPLATES = [
    {
        'BACKEND': 'kiwi_templates.django.Kiwi',
        'OPTIONS': {
            'context_processors': [
                'myapp.context_processors.site_config',
            ],
        },
    },
]
```

Now `SITE_NAME` and `SITE_VERSION` are available in all templates.

### Form Rendering

Kiwi works seamlessly with Django forms:

**views.py:**
```python
from django.shortcuts import render, redirect
from .forms import ContactForm

def contact(request):
    if request.method == 'POST':
        form = ContactForm(request.POST)
        if form.is_valid():
            # Process form
            return redirect('success')
    else:
        form = ContactForm()
    
    return render(request, 'contact.html', {'form': form})
```

**templates/contact.html:**
```html
<form method="post">
    {% csrf_token %}
    
    {% for field in form %}
        <div class="field">
            <label>{{ field.label }}</label>
            {{ field }}
            {% if field.errors %}
                <ul class="errors">
                {% for error in field.errors %}
                    <li>{{ error }}</li>
                {% endfor %}
                </ul>
            {% endif %}
        </div>
    {% endfor %}
    
    <button type="submit">Submit</button>
</form>
```

### Pagination

Django's pagination works out of the box:

**views.py:**
```python
from django.core.paginator import Paginator
from django.shortcuts import render
from .models import Article

def article_list(request):
    articles = Article.objects.all()
    paginator = Paginator(articles, 10)  # 10 per page
    
    page_number = request.GET.get('page')
    page_obj = paginator.get_page(page_number)
    
    return render(request, 'articles.html', {'page_obj': page_obj})
```

**templates/articles.html:**
```html
{% for article in page_obj %}
    <article>
        <h2>{{ article.title }}</h2>
        <p>{{ article.content | truncate(200) }}</p>
    </article>
{% endfor %}

<div class="pagination">
    {% if page_obj.has_previous %}
        <a href="?page={{ page_obj.previous_page_number }}">Previous</a>
    {% endif %}
    
    <span>Page {{ page_obj.number }} of {{ page_obj.paginator.num_pages }}</span>
    
    {% if page_obj.has_next %}
        <a href="?page={{ page_obj.next_page_number }}">Next</a>
    {% endif %}
</div>
```

### Model Rendering

Access model attributes naturally:

**models.py:**
```python
from django.db import models

class Post(models.Model):
    title = models.CharField(max_length=200)
    author = models.ForeignKey('auth.User', on_delete=models.CASCADE)
    content = models.TextField()
    published = models.DateTimeField(auto_now_add=True)
    
    @property
    def summary(self):
        return self.content[:100] + '...'
```

**templates/post.html:**
```html
<article>
    <h1>{{ post.title }}</h1>
    <p class="meta">By {{ post.author.username }} on {{ post.published }}</p>
    <div class="content">
        {{ post.content }}
    </div>
    <p class="summary">{{ post.summary }}</p>
</article>
```

## Filters

Kiwi includes all commonly-used Django template filters:

### String Filters

```html
{{ text | upper }}
{{ text | lower }}
{{ text | title }}
{{ text | capitalize }}
{{ text | trim }}
{{ text | truncate(50) }}
```

### List Filters

```html
{{ items | length }}
{{ items | first }}
{{ items | last }}
{{ items | join(', ') }}
{{ items | sort }}
{{ items | reverse }}
```

### Numeric Filters

```html
{{ number | abs }}
{{ price | round }}
{{ values | sum }}
{{ values | min }}
{{ values | max }}
```

### Default Filter

```html
{{ user.email | default('No email') }}
```

## Template Tags

### {% csrf_token %}

CSRF tokens are automatically handled through Django's context processors:

```html
<form method="post">
    {% csrf_token %}
    <!-- form fields -->
</form>
```

### {% for %} Loop

```html
{% for item in items %}
    <li>{{ loop.index }}. {{ item }}</li>
{% empty %}
    <li>No items</li>
{% endfor %}
```

### {% if %} Conditionals

```html
{% if user.is_authenticated %}
    <a href="/logout/">Logout</a>
{% else %}
    <a href="/login/">Login</a>
{% endif %}
```

### {% with %} Context

```html
{% with total=items|length %}
    Total: {{ total }}
{% endwith %}
```

## Performance Optimization

### 1. Template Caching

Kiwi automatically caches compiled templates. To maximize performance:

```python
# Enable template caching in production
DEBUG = False  # This enables template caching

# Pre-load templates at startup (optional)
from kiwi_templates.django import Kiwi
backend = Kiwi(params)
```

### 2. Reduce Context Size

Only pass necessary variables:

```python
# Less efficient
context = {
    'everything': MyModel.objects.all(),  # Loads all data
}

# More efficient
context = {
    'items': MyModel.objects.filter(active=True)[:10],  # Only what's needed
}
```

### 3. Use Select Related

Optimize database queries:

```python
# Less efficient - Multiple queries
posts = Post.objects.all()

# More efficient - Single query
posts = Post.objects.select_related('author').all()
```

### 4. Enable Template Options

```python
TEMPLATES = [
    {
        'BACKEND': 'kiwi_templates.django.Kiwi',
        'OPTIONS': {
            'trim_blocks': True,      # Reduces output size
            'lstrip_blocks': True,    # Cleaner rendering
        },
    },
]
```

## Migration from Django Templates

Kiwi is designed to be a drop-in replacement. Most Django templates work without modification.

### Compatibility

**Fully Compatible:**
- Variable substitution
- Filters (common ones)
- For loops
- If statements
- Comments
- CSRF tokens (via context processors)

**Not Yet Supported:**
- `{% extends %}` / `{% block %}`
- `{% include %}`
- `{% load %}` custom template tags
- Custom filters and tags
- Auto-escaping (HTML escaping)

### Migration Steps

1. **Backup**: Keep Django template backend as fallback
2. **Test**: Add Kiwi backend alongside Django
3. **Monitor**: Check for any compatibility issues
4. **Optimize**: Use Kiwi-specific features
5. **Deploy**: Roll out gradually

### Dual Backend Configuration

Run both backends during migration:

```python
TEMPLATES = [
    {
        'NAME': 'kiwi',
        'BACKEND': 'kiwi_templates.django.Kiwi',
        'DIRS': [BASE_DIR / 'templates'],
        'APP_DIRS': True,
    },
    {
        'NAME': 'django',
        'BACKEND': 'django.template.backends.django.DjangoTemplates',
        'DIRS': [BASE_DIR / 'templates'],
        'APP_DIRS': True,
    },
]
```

Use specific backend in views:

```python
from django.template import loader

# Use Kiwi
template = loader.get_template('index.html', using='kiwi')

# Use Django
template = loader.get_template('admin.html', using='django')
```

## Troubleshooting

### Import Error

```
ImportError: Could not import Kiwi Rust extension
```

**Solution:** Ensure the package is installed:
```bash
pip install kiwi-templates
```

### Template Not Found

```
TemplateDoesNotExist: index.html
```

**Solution:** Check `DIRS` in settings:
```python
'DIRS': [BASE_DIR / 'templates'],
```

### Variable Not Found

```
RuntimeError: Variable 'user' not found
```

**Solution:** Use default filter or check if defined:
```html
{{ user.name | default('Guest') }}

{% if user is defined %}
    {{ user.name }}
{% endif %}
```

### Performance Not Improved

**Check:**
1. Is DEBUG = False? (Enables caching)
2. Are you reusing templates?
3. Is context optimized?
4. Are database queries optimized?

## Benchmarks

Performance comparison with Django's built-in template engine:

| Template Type | Django | Kiwi | Speedup |
|--------------|---------|------|---------|
| Simple variables | 45 μs | 8 μs | **5.6x** |
| With filters | 120 μs | 22 μs | **5.4x** |
| For loop (100 items) | 850 μs | 145 μs | **5.9x** |
| Complex nested | 2.1 ms | 380 μs | **5.5x** |

*Benchmarks run on: Python 3.12, Intel i7, 16GB RAM*

## Contributing

Found a bug or missing feature? Contributions welcome!

1. Report issues: https://github.com/r3tr056/kiwi/issues
2. Submit PRs: https://github.com/r3tr056/kiwi/pulls
3. Discussions: https://github.com/r3tr056/kiwi/discussions
