# The admin site

Django generates a complete, production-grade **admin interface** for your models
- a CRUD UI your team can use immediately, with zero custom HTML.

## Enable it

The admin app is in `INSTALLED_APPS` by default. Create a login and run the
server:

```bash
python manage.py migrate
python manage.py createsuperuser
python manage.py runserver
# visit http://127.0.0.1:8000/admin/
```

## Register your models

```python
# blog/admin.py
from django.contrib import admin
from .models import Author, Article

admin.site.register(Author)
admin.site.register(Article)
```

That alone gives you list, add, edit, and delete pages for both models.

## Customising with ModelAdmin

For real control, use the `@admin.register` decorator with a `ModelAdmin` class:

```python
from django.contrib import admin
from .models import Article


@admin.register(Article)
class ArticleAdmin(admin.ModelAdmin):
    list_display = ("title", "author", "published", "is_draft")
    list_filter = ("is_draft", "published")
    search_fields = ("title", "body")
    ordering = ("-published",)
    list_editable = ("is_draft",)
```

- `list_display` - columns in the change list.
- `list_filter` - a sidebar of filters.
- `search_fields` - a search box.
- `list_editable` - edit fields right in the list.

```mermaid
flowchart LR
  M["Model (Article)"] --> R["admin.register(Article, ArticleAdmin)"]
  R --> UI["Auto-generated admin: list, add, edit, delete, search, filter"]
```

> **Practical insight:** the admin is for **trusted staff**, not end users -
> it exposes your data model directly. Build separate, permission-scoped views
> for the public; use the admin for internal back-office work.

**Next:** the Intermediate course - forms, class-based views, and querysets.
