# Settings, static & media files

`settings.py` configures everything: the database, installed apps, middleware,
templates, and where files live.

## Key settings

```python
# mysite/settings.py
import os
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent

SECRET_KEY = os.environ["DJANGO_SECRET_KEY"]     # never hard-code in prod
DEBUG = os.environ.get("DJANGO_DEBUG", "0") == "1"
ALLOWED_HOSTS = ["example.com", "www.example.com"]

DATABASES = {
    "default": {
        "ENGINE": "django.db.backends.postgresql",
        "NAME": "mysite",
        "USER": "mysite",
        "PASSWORD": os.environ["DB_PASSWORD"],
        "HOST": "localhost",
        "PORT": "5432",
    }
}
```

## Static vs. media files

These are different and often confused:

- **Static files** - CSS, JS, images that *ship with your code*. Authored by you.
- **Media files** - files *uploaded by users* at runtime (avatars, attachments).

```python
STATIC_URL = "/static/"
STATIC_ROOT = BASE_DIR / "staticfiles"   # where collectstatic gathers them
STATICFILES_DIRS = [BASE_DIR / "static"] # extra source dirs in dev

MEDIA_URL = "/media/"
MEDIA_ROOT = BASE_DIR / "media"          # where uploads are stored
```

```mermaid
flowchart LR
  DEV["dev: app static/ dirs"] -->|collectstatic| SR["STATIC_ROOT (staticfiles/)"]
  SR --> WEB["web server / CDN serves /static/"]
  UPL["user upload"] --> MR["MEDIA_ROOT (media/)"]
  MR --> WEB2["served at /media/"]
```

## Using static files in templates

```html+django
{% raw %}{% load static %}
<link rel="stylesheet" href="{% static 'css/site.css' %}">
<img src="{% static 'img/logo.png' %}" alt="logo">{% endraw %}
```

## Collecting static for production

```bash
python manage.py collectstatic    # copies all static files into STATIC_ROOT
```

In production a web server (nginx) or a CDN serves `STATIC_ROOT` directly -
Django itself does not serve static files efficiently.

> **Practical insight:** keep secrets (`SECRET_KEY`, DB passwords, API keys) in
> **environment variables**, never in `settings.py` in git. Split settings into
> `base`/`dev`/`prod` or read from the environment so the same code runs safely
> everywhere.

**Next:** the Advanced course - DRF, middleware, signals, performance, testing,
and deployment.
