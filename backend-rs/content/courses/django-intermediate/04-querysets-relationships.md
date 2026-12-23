# QuerySets & relationships

A **QuerySet** is a lazy, chainable representation of a database query. Nothing
hits the database until you iterate, slice, or otherwise evaluate it.

## Filtering and excluding

```python
Article.objects.filter(is_draft=False)              # WHERE is_draft = false
Article.objects.exclude(author__name="Ada")         # WHERE NOT ...
Article.objects.filter(is_draft=False).order_by("title")
```

## Field lookups

Lookups use the `field__lookup=value` syntax:

```python
Article.objects.filter(title__icontains="django")   # case-insensitive LIKE
Article.objects.filter(published__year=2026)         # by year
Article.objects.filter(published__gte="2026-01-01")  # >=
Article.objects.filter(author__email__endswith=".org")  # span relationship
```

The double underscore `__` both spans relationships (`author__email`) and
selects a lookup (`__icontains`).

## Relationships: FK, O2O, M2M

```python
class Tag(models.Model):
    name = models.CharField(max_length=50)


class Article(models.Model):
    # ... ForeignKey to Author from earlier ...
    tags = models.ManyToManyField(Tag, related_name="articles")
```

```mermaid
erDiagram
  AUTHOR ||--o{ ARTICLE : writes
  ARTICLE }o--o{ TAG : "tagged with"
  TAG {
    int id PK
    string name
  }
```

Traversing them:

```python
article.author.name                  # follow ForeignKey
author.articles.all()                # reverse FK (related_name)
article.tags.all()                    # M2M forward
tag.articles.all()                    # M2M reverse
article.tags.add(tag1, tag2)          # link
```

## Aggregation and Q objects

```python
from django.db.models import Count, Q

Author.objects.annotate(n=Count("articles"))         # count per author
Article.objects.filter(Q(is_draft=False) | Q(author__name="Ada"))  # OR
```

`Q` objects let you build complex `AND`/`OR`/`NOT` conditions; `annotate` adds
computed columns per row.

> **Practical insight:** QuerySets are **lazy and cached** - assign one to a
> variable and reuse it, and the query runs once. But calling `.filter()` again
> builds a *new* query. Knowing when a QuerySet hits the database is the key to
> avoiding surprise queries.

**Next:** knowing who's logged in - authentication.
