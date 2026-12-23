# Migrations in depth

**Migrations** are versioned, ordered files that describe how to evolve your
database schema. Each is a Python file in an app's `migrations/` folder.

## The two commands

```bash
python manage.py makemigrations     # detect model changes, write a migration
python manage.py migrate            # apply unapplied migrations to the DB
python manage.py showmigrations     # see what's applied (and what isn't)
python manage.py sqlmigrate blog 0002   # preview the SQL a migration runs
```

## Dependencies and ordering

Migrations form a directed graph. Each migration declares the ones it depends
on, so Django applies them in a consistent order even across apps:

```python
# blog/migrations/0002_article_tags.py
from django.db import migrations, models


class Migration(migrations.Migration):
    dependencies = [
        ("blog", "0001_initial"),       # this app's previous migration
        ("auth", "0012_alter_user_first_name_max_length"),  # cross-app dep
    ]
    operations = [
        migrations.AddField(
            model_name="article",
            name="views",
            field=models.PositiveIntegerField(default=0),
        ),
    ]
```

```mermaid
flowchart LR
  M1["0001_initial"] --> M2["0002_add_tags"]
  M2 --> M3["0003_add_index"]
  AUTH["auth.0012"] --> M2
```

## Data migrations

Schema migrations change structure; **data migrations** change *content* (e.g.
backfilling a new column). Use `RunPython` with the historical model:

```python
from django.db import migrations


def set_default_slugs(apps, schema_editor):
    Article = apps.get_model("blog", "Article")     # historical version
    for article in Article.objects.all():
        article.slug = article.title.lower().replace(" ", "-")
        article.save(update_fields=["slug"])


class Migration(migrations.Migration):
    dependencies = [("blog", "0003_article_slug")]
    operations = [
        migrations.RunPython(set_default_slugs, migrations.RunPython.noop),
    ]
```

Always use `apps.get_model(...)` inside data migrations - it gives the model as
it existed *at that point in history*, not your current code.

> **Practical insight:** commit migration files to git and **never edit an
> applied migration** - generate a new one instead. Provide a reverse function
> (or `noop`) so migrations can roll back cleanly.

**Next:** configuration and assets - settings, static, and media files.
