"""
Kiwi Django Template Backend

A high-performance Django template backend powered by Kiwi,
a Rust-based Jinja2-compatible template engine.
"""

from django.template import TemplateDoesNotExist, TemplateSyntaxError
from django.template.backends.base import BaseEngine
from django.template.backends.utils import csrf_input_lazy, csrf_token_lazy
from django.utils.functional import cached_property
from django.utils.module_loading import import_string
import os

try:
    from . import Environment as KiwiEnvironment
except ImportError:
    raise ImportError(
        "Kiwi is not installed. Install it with: pip install kiwi-templates"
    )


class Kiwi(BaseEngine):
    """
    Django template backend for Kiwi template engine.
    
    Configuration example in settings.py:
    
    TEMPLATES = [{
        'BACKEND': 'kiwi_templates.django.Kiwi',
        'DIRS': [os.path.join(BASE_DIR, 'templates')],
        'APP_DIRS': True,
        'OPTIONS': {
            'trim_blocks': True,
            'lstrip_blocks': True,
            'autoescape': True,
            'context_processors': [
                'django.template.context_processors.debug',
                'django.template.context_processors.request',
                'django.contrib.auth.context_processors.auth',
                'django.contrib.messages.context_processors.messages',
            ],
        },
    }]
    """

    app_dirname = "templates"

    def __init__(self, params):
        params = params.copy()
        options = params.pop("OPTIONS").copy()
        super().__init__(params)

        self.context_processors = options.pop("context_processors", [])

        # Kiwi environment options
        self.trim_blocks = options.pop("trim_blocks", False)
        self.lstrip_blocks = options.pop("lstrip_blocks", False)
        self.keep_trailing_newline = options.pop("keep_trailing_newline", False)
        self.autoescape = options.pop("autoescape", True)

        if options:
            raise RuntimeError(
                "Unknown options for Kiwi backend: {}".format(", ".join(options))
            )

    @cached_property
    def environment(self):
        """Create and configure the Kiwi environment."""
        env = KiwiEnvironment(
            trim_blocks=self.trim_blocks,
            lstrip_blocks=self.lstrip_blocks,
            keep_trailing_newline=self.keep_trailing_newline,
        )

        # Load all templates from template directories
        for template_dir in self.template_dirs:
            self._load_templates_from_dir(env, template_dir)

        return env

    def _load_templates_from_dir(self, env, directory):
        """Recursively load all templates from a directory."""
        if not os.path.exists(directory):
            return

        for root, dirs, files in os.walk(directory):
            for filename in files:
                if filename.endswith((".html", ".txt", ".xml", ".json", ".jinja", ".j2")):
                    filepath = os.path.join(root, filename)
                    # Create template name relative to directory
                    template_name = os.path.relpath(filepath, directory)
                    try:
                        with open(filepath, "r", encoding="utf-8") as f:
                            source = f.read()
                        env.add_template(template_name, source)
                    except Exception as e:
                        # Log error but continue loading other templates
                        print(f"Warning: Failed to load template {template_name}: {e}")

    def from_string(self, template_code):
        """Create a template from a string."""
        return Template(self.environment, template_code, is_string=True)

    def get_template(self, template_name):
        """Load a template by name."""
        try:
            return Template(self.environment, template_name, is_string=False)
        except Exception as e:
            raise TemplateDoesNotExist(template_name) from e


class Template:
    """Wrapper for Kiwi templates to match Django's template API."""

    def __init__(self, environment, template_name_or_source, is_string=False):
        self.environment = environment
        self.template_name_or_source = template_name_or_source
        self.is_string = is_string
        self.backend = None

    def render(self, context=None, request=None):
        """Render the template with the given context."""
        if context is None:
            context = {}
        else:
            context = dict(context)

        # Add Django-specific variables
        if request is not None:
            context["request"] = self._serialize_request(request)
            context["csrf_input"] = csrf_input_lazy(request)
            context["csrf_token"] = csrf_token_lazy(request)

        # Process context processors if available
        if self.backend and hasattr(self.backend, "context_processors"):
            for processor in self.backend.context_processors:
                if isinstance(processor, str):
                    processor = import_string(processor)
                if request is not None:
                    processor_context = processor(request)
                    if processor_context:
                        context.update(processor_context)

        try:
            if self.is_string:
                return self.environment.render_string(
                    self.template_name_or_source, context
                )
            else:
                return self.environment.render_template(
                    self.template_name_or_source, context
                )
        except Exception as e:
            raise TemplateSyntaxError(str(e)) from e

    def _serialize_request(self, request):
        """Convert Django request to a serializable format."""
        return {
            "method": request.method,
            "path": request.path,
            "user": self._serialize_user(request.user) if hasattr(request, "user") else None,
            "GET": dict(request.GET),
            "POST": dict(request.POST) if request.method == "POST" else {},
            "META": {
                k: v for k, v in request.META.items() 
                if isinstance(v, (str, int, float, bool))
            },
        }

    def _serialize_user(self, user):
        """Convert Django user to a serializable format."""
        try:
            return {
                "id": user.id if user.is_authenticated else None,
                "username": user.username if user.is_authenticated else "",
                "is_authenticated": user.is_authenticated,
                "is_staff": user.is_staff if user.is_authenticated else False,
                "is_superuser": user.is_superuser if user.is_authenticated else False,
            }
        except Exception:
            return None
