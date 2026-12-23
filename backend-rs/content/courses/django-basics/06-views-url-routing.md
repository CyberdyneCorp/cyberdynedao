# Views & URL routing

A **view** takes an `HttpRequest` and returns an `HttpResponse`. The simplest
view is a plain function.

```python
# blog/views.py
from django.shortcuts import render, get_object_or_404
from .models import Article


def article_list(request):
    articles = Article.objects.filter(is_draft=False)
    return render(request, "blog/article_list.html", {"articles": articles})


def article_detail(request, pk):
    article = get_object_or_404(Article, pk=pk)
    return render(request, "blog/article_detail.html", {"article": article})
```

`render(request, template, context)` loads a template, fills it with the
**context** dict, and returns an `HttpResponse`. `get_object_or_404` fetches a
row or raises a clean 404.

## Wiring URLs

Each app gets its own `urls.py`, included from the project's root router.

```python
# blog/urls.py
from django.urls import path
from . import views

app_name = "blog"
urlpatterns = [
    path("", views.article_list, name="list"),
    path("<int:pk>/", views.article_detail, name="detail"),
]
```

```python
# mysite/urls.py (root)
from django.contrib import admin
from django.urls import include, path

urlpatterns = [
    path("admin/", admin.site.urls),
    path("articles/", include("blog.urls")),   # delegates to the app
]
```

## Path converters & routing flow

`<int:pk>` is a **path converter**: it matches an integer and passes it to the
view as `pk`. Others include `<str:slug>`, `<slug:slug>`, and `<uuid:id>`.

```mermaid
flowchart TD
  REQ["GET /articles/5/"] --> ROOT["root urls.py"]
  ROOT -->|include blog.urls| APP["blog/urls.py"]
  APP -->|"match &lt;int:pk&gt;"| VIEW["article_detail(request, pk=5)"]
  VIEW --> RESP["HttpResponse (rendered)"]
```

## Reversing URLs

Never hard-code paths. Use the `name` to build URLs:

```python
from django.urls import reverse
reverse("blog:detail", kwargs={"pk": 5})   # -> "/articles/5/"
```

In templates: `{% raw %}{% url 'blog:detail' article.pk %}{% endraw %}`.

> **Practical insight:** namespacing with `app_name` plus `name=` lets you change
> URL structure later without touching every template and view - reverse by name,
> not by string.

**Next:** rendering HTML - templates.
