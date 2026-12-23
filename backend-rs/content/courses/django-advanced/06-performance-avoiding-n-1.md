# Performance & avoiding N+1

The single most common Django performance bug is the **N+1 query**: one query to
fetch a list, then one extra query per item to follow a relationship.

## The N+1 problem

```python
# BAD: 1 query for articles, then 1 per article for its author = N+1 queries
for article in Article.objects.all():
    print(article.author.name)        # hits the DB every iteration
```

## select_related and prefetch_related

- **`select_related`** - for `ForeignKey`/`OneToOne`. Does a SQL **JOIN**, so the
  related object comes back in one query.
- **`prefetch_related`** - for `ManyToMany` and reverse FK. Does a **second**
  query and joins in Python.

```python
# GOOD: 1 query total (JOIN) instead of N+1
for article in Article.objects.select_related("author"):
    print(article.author.name)

# M2M / reverse FK: 2 queries total instead of N+1
authors = Author.objects.prefetch_related("articles")
```

```mermaid
flowchart TD
  NAIVE["Naive loop: 1 + N queries"] -->|select_related FK| ONE["1 query (JOIN)"]
  NAIVE -->|prefetch_related M2M| TWO["2 queries (separate + join in Python)"]
```

## Caching

Cache expensive results so you don't recompute them every request:

```python
# settings.py
CACHES = {"default": {
    "BACKEND": "django.core.cache.backends.redis.RedisCache",
    "LOCATION": "redis://127.0.0.1:6379",
}}
```

```python
from django.core.cache import cache

data = cache.get("top_articles")
if data is None:
    data = list(Article.objects.filter(is_draft=False)[:10])
    cache.set("top_articles", data, timeout=300)   # 5 minutes
```

## Indexing

Add database **indexes** on columns you filter or order by often:

```python
class Article(models.Model):
    slug = models.SlugField(db_index=True)
    published = models.DateField()

    class Meta:
        indexes = [models.Index(fields=["is_draft", "published"])]
```

## Measuring

Use `.only()`/`.defer()` to limit columns, and inspect queries:

```python
from django.db import connection
print(len(connection.queries))     # query count (DEBUG=True)
print(Article.objects.all().query) # the SQL Django will run
```

> **Practical insight:** measure before optimising. Install **django-debug-toolbar**
> in dev to see the exact queries each page runs - the N+1 culprits jump out.
> Fix them with `select_related`/`prefetch_related` first; reach for caching only
> once the queries themselves are tight.

**Next:** proving it works - testing.
