"""
Kiwi - A blazingly fast Jinja2-compatible template engine for Python/Django.

Kiwi is a high-performance template engine written in Rust that provides
full Jinja2 syntax compatibility for Django projects. It offers significant
performance improvements over the default Django template engine.

Basic Usage:
    >>> from kiwi_templates import Template
    >>> template = Template("Hello, {{ name }}!")
    >>> template.render({"name": "World"})
    'Hello, World!'

Django Integration:
    Add to your Django settings:
    
    TEMPLATES = [
        {
            'BACKEND': 'kiwi_templates.django.Kiwi',
            'DIRS': [BASE_DIR / 'templates'],
            'APP_DIRS': True,
            'OPTIONS': {
                'context_processors': [
                    # Your context processors
                ],
            },
        },
    ]
"""

__version__ = "0.1.0"
__author__ = "Kiwi Contributors"
__license__ = "MIT"

try:
    from .kiwi import Template, Environment, TemplateRef
    __all__ = ["Template", "Environment", "TemplateRef", "__version__"]
except ImportError as e:
    # Provide helpful error message if Rust extension is not built
    import sys
    print(
        f"Error: Could not import Kiwi Rust extension: {e}\n"
        "Please ensure the package is properly installed:\n"
        "  pip install kiwi-templates\n"
        "Or build from source:\n"
        "  maturin develop --release --features python",
        file=sys.stderr
    )
    raise
