# What is Django & the MTV pattern

**Django** is a high-level Python web framework that ships with everything you
need to build a database-backed website: an ORM, a URL router, a templating
engine, forms, authentication, and an automatic admin. Its motto is
*"the web framework for perfectionists with deadlines"* - it favours
**convention over configuration** and **"batteries included"**.

## The MTV pattern

Django organises code into **Model - Template - View** (MTV), its take on the
classic MVC idea:

- **Model** - your data and business rules, mapped to database tables by the ORM.
- **Template** - the presentation layer: HTML with placeholders.
- **View** - the glue: it receives a request, talks to models, and returns a
  response (often a rendered template).

The URL **router** sits in front, mapping a URL to the view that handles it.

```mermaid
flowchart LR
  REQ["HTTP request"] --> URLS["urls.py (router)"]
  URLS --> VIEW["View (Python function/class)"]
  VIEW --> MODEL["Model (ORM -> database)"]
  MODEL --> VIEW
  VIEW --> TPL["Template (HTML)"]
  TPL --> RESP["HTTP response"]
```

## The request/response lifecycle

Every request flows through middleware, the router, your view, and back:

```mermaid
sequenceDiagram
  participant B as Browser
  participant M as Middleware
  participant U as URLconf
  participant V as View
  participant D as Database
  B->>M: GET /articles/5/
  M->>U: resolve path
  U->>V: call article_detail(request, pk=5)
  V->>D: Article.objects.get(pk=5)
  D-->>V: row
  V-->>B: 200 OK (rendered HTML)
```

## Install and check the version

```bash
python -m venv .venv
source .venv/bin/activate
pip install "Django>=5.0"
python -m django --version   # 5.x
```

> **Why Django?** Instagram, Mozilla, and many others run on it. You get a
> secure, well-trodden path: it handles CSRF, SQL-injection-safe queries, and
> password hashing for you, so you spend time on *your* features.

**Next:** how a Django project is laid out - projects and apps.
