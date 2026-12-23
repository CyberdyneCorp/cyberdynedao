# Class-based views

**Class-based views (CBVs)** package common patterns - listing, showing,
creating, updating, deleting - into reusable classes, so you write far less code
than function views for standard CRUD.

## Generic display views

```python
# blog/views.py
from django.views.generic import ListView, DetailView
from .models import Article


class ArticleListView(ListView):
    model = Article
    template_name = "blog/article_list.html"
    context_object_name = "articles"
    paginate_by = 10

    def get_queryset(self):
        return Article.objects.filter(is_draft=False)


class ArticleDetailView(DetailView):
    model = Article
    template_name = "blog/article_detail.html"
```

`ListView` handles the query, pagination, and context; `DetailView` fetches one
object by `pk` (or `slug`) from the URL.

## Generic editing views

```python
from django.urls import reverse_lazy
from django.views.generic import CreateView, UpdateView, DeleteView
from .models import Article


class ArticleCreateView(CreateView):
    model = Article
    fields = ["title", "body", "is_draft"]
    success_url = reverse_lazy("blog:list")


class ArticleDeleteView(DeleteView):
    model = Article
    success_url = reverse_lazy("blog:list")
```

`CreateView`/`UpdateView` build a `ModelForm` for you and handle GET (show form)
and POST (validate and save). Use `reverse_lazy` for `success_url` because URLs
aren't loaded when the class body runs.

## Wiring CBVs to URLs

CBVs are connected via `.as_view()`:

```python
# blog/urls.py
from django.urls import path
from . import views

urlpatterns = [
    path("", views.ArticleListView.as_view(), name="list"),
    path("<int:pk>/", views.ArticleDetailView.as_view(), name="detail"),
    path("new/", views.ArticleCreateView.as_view(), name="create"),
]
```

```mermaid
flowchart TD
  BASE["View / TemplateView"] --> LIST["ListView"]
  BASE --> DETAIL["DetailView"]
  BASE --> CREATE["CreateView"]
  BASE --> UPDATE["UpdateView"]
  BASE --> DELETE["DeleteView"]
```

> **Practical insight:** reach for a CBV when your view matches a generic pattern
> (list, detail, CRUD) and override hooks like `get_queryset` or
> `get_context_data`. For genuinely custom logic, a function view is clearer -
> use the right tool, not the fanciest one.

**Next:** querying data well - QuerySets and relationships.
