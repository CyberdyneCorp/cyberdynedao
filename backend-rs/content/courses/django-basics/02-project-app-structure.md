# Project & app structure

A Django **project** is the whole site; an **app** is a reusable, focused module
within it (e.g. `blog`, `accounts`, `payments`). One project contains many apps.

## Create a project and an app

```bash
django-admin startproject mysite      # creates the project
cd mysite
python manage.py startapp blog        # creates an app
python manage.py runserver            # dev server at http://127.0.0.1:8000/
```

The layout you get:

```text
mysite/
  manage.py              # CLI entry point (runserver, migrate, ...)
  mysite/                # the "project package"
    __init__.py
    settings.py          # configuration
    urls.py              # root URL router
    asgi.py / wsgi.py    # server entry points
  blog/                  # an app
    __init__.py
    admin.py             # admin registrations
    apps.py              # app config
    models.py            # data models
    views.py             # request handlers
    migrations/          # schema changes over time
    tests.py
```

```mermaid
flowchart TD
  PROJ["Project: mysite"] --> S["settings.py"]
  PROJ --> RU["root urls.py"]
  PROJ --> A1["app: blog"]
  PROJ --> A2["app: accounts"]
  A1 --> M1["models.py"]
  A1 --> V1["views.py"]
  A1 --> U1["urls.py"]
```

## Register the app

An app only becomes active once it is listed in `settings.py`:

```python
# mysite/settings.py
INSTALLED_APPS = [
    "django.contrib.admin",
    "django.contrib.auth",
    "django.contrib.contenttypes",
    "django.contrib.sessions",
    "django.contrib.messages",
    "django.contrib.staticfiles",
    "blog",            # <-- your app
]
```

## manage.py: your control panel

`manage.py` is a thin wrapper around `django-admin` that knows your settings:

```bash
python manage.py runserver        # start the dev server
python manage.py makemigrations   # generate migration files from model changes
python manage.py migrate          # apply migrations to the database
python manage.py createsuperuser  # make an admin login
python manage.py shell            # interactive shell with Django loaded
```

> **Practical insight:** keep apps **small and single-purpose** so they can be
> reused across projects. A good rule: an app should do one thing
> (authentication, a blog, a cart) and be describable in a sentence.

**Next:** describing your data - models and the ORM.
