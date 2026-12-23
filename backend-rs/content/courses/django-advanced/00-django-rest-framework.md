# Django REST Framework

**Django REST Framework (DRF)** is the standard library for building web APIs on
Django. It adds serializers, class-based API views, viewsets, routers, auth, and
a browsable API.

```bash
pip install djangorestframework
# add "rest_framework" to INSTALLED_APPS
```

## Serializers

A **serializer** converts model instances to JSON (and validates JSON on the way
in) - the API equivalent of a form.

```python
# blog/serializers.py
from rest_framework import serializers
from .models import Article


class ArticleSerializer(serializers.ModelSerializer):
    author_name = serializers.CharField(source="author.name", read_only=True)

    class Meta:
        model = Article
        fields = ["id", "title", "body", "is_draft", "author", "author_name"]
        read_only_fields = ["id"]
```

## ViewSets and routers

A **ViewSet** bundles list/create/retrieve/update/destroy; a **router** wires the
URLs automatically.

```python
# blog/api.py
from rest_framework import viewsets, permissions
from .models import Article
from .serializers import ArticleSerializer


class ArticleViewSet(viewsets.ModelViewSet):
    queryset = Article.objects.select_related("author").all()
    serializer_class = ArticleSerializer
    permission_classes = [permissions.IsAuthenticatedOrReadOnly]
```

```python
# mysite/urls.py
from rest_framework.routers import DefaultRouter
from blog.api import ArticleViewSet

router = DefaultRouter()
router.register("articles", ArticleViewSet)

urlpatterns = [path("api/", include(router.urls))]
```

The router generates `GET/POST /api/articles/` and
`GET/PUT/PATCH/DELETE /api/articles/{id}/` from that one registration.

## The DRF request flow

```mermaid
flowchart LR
  REQ["HTTP request"] --> ROUTER["Router -> ViewSet"]
  ROUTER --> AUTH["Authentication + Permissions"]
  AUTH --> VIEW["ViewSet action (list/create/...)"]
  VIEW --> SER["Serializer (validate / serialize)"]
  SER --> MODEL["QuerySet / Model"]
  MODEL --> SER
  SER --> RESP["JSON response"]
```

> **Practical insight:** scope each ViewSet's `queryset` to what the user may see
> and set `permission_classes` explicitly - the default open API is convenient in
> dev but unsafe in production. `select_related`/`prefetch_related` on the
> queryset keeps list endpoints fast (next lesson).

**Next:** what wraps every request - middleware.
