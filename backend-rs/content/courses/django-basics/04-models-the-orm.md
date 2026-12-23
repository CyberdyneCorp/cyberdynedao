# Models & the ORM

A **model** is a Python class that maps to a database table; each attribute is a
column. Django's **ORM** (Object-Relational Mapper) lets you query the database
in Python instead of writing SQL.

```python
# blog/models.py
from django.db import models


class Author(models.Model):
    name = models.CharField(max_length=100)
    email = models.EmailField(unique=True)

    def __str__(self):
        return self.name


class Article(models.Model):
    title = models.CharField(max_length=200)
    body = models.TextField()
    published = models.DateField(auto_now_add=True)
    is_draft = models.BooleanField(default=True)
    author = models.ForeignKey(
        Author, on_delete=models.CASCADE, related_name="articles"
    )

    class Meta:
        ordering = ["-published"]

    def __str__(self):
        return self.title
```

## Relationships as an ER diagram

`ForeignKey` is a one-to-many link. Django also offers `OneToOneField` and
`ManyToManyField`.

```mermaid
erDiagram
  AUTHOR ||--o{ ARTICLE : writes
  AUTHOR {
    int id PK
    string name
    string email
  }
  ARTICLE {
    int id PK
    string title
    text body
    date published
    bool is_draft
    int author_id FK
  }
```

## Migrations: turning models into tables

Models are just Python until you create and apply **migrations**:

```bash
python manage.py makemigrations   # writes blog/migrations/0001_initial.py
python manage.py migrate          # creates/updates the actual tables
```

`makemigrations` records *what changed*; `migrate` *applies* those changes to
the database. Migrations are versioned files you commit to git.

## Querying with the ORM

```python
# python manage.py shell
from blog.models import Article, Author

# Create
ed = Author.objects.create(name="Ada", email="ada@example.com")
Article.objects.create(title="Hello", body="...", author=ed, is_draft=False)

# Read
Article.objects.all()                          # every row
Article.objects.filter(is_draft=False)         # WHERE is_draft = false
Article.objects.get(pk=1)                       # one row by primary key
ed.articles.all()                               # reverse FK via related_name

# Update / delete
Article.objects.filter(pk=1).update(is_draft=True)
Article.objects.filter(is_draft=True).delete()
```

> **Practical insight:** always define `__str__` on a model - it controls how
> objects appear in the admin and the shell, turning "Article object (5)" into
> the actual title.

**Next:** turning a request into a response - views and URLs.
