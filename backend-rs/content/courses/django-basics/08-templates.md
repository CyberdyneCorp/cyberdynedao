# Templates

Templates are HTML files with the **Django Template Language** (DTL) - a small,
deliberately limited language so logic stays in views, not markup.

## Variables, tags, and filters

- **Variables**: `{% raw %}{{ article.title }}{% endraw %}`
- **Tags** (logic): `{% raw %}{% for %}{% endraw %}`, `{% raw %}{% if %}{% endraw %}`, `{% raw %}{% url %}{% endraw %}`
- **Filters** (transform): `{% raw %}{{ article.published|date:"Y-m-d" }}{% endraw %}`

```html+django
{% raw %}{# blog/templates/blog/article_list.html #}
<h1>Articles</h1>
<ul>
  {% for article in articles %}
    <li>
      <a href="{% url 'blog:detail' article.pk %}">{{ article.title }}</a>
      <small>{{ article.published|date:"M d, Y" }}</small>
    </li>
  {% empty %}
    <li>No articles yet.</li>
  {% endfor %}
</ul>{% endraw %}
```

## Template inheritance

The most important feature: a **base** template defines `block`s that child
templates override. This is how you share a header, nav, and footer.

```html+django
{% raw %}{# templates/base.html #}
<!doctype html>
<html>
<head><title>{% block title %}My Site{% endblock %}</title></head>
<body>
  <nav>...</nav>
  <main>{% block content %}{% endblock %}</main>
</body>
</html>{% endraw %}
```

```html+django
{% raw %}{# blog/templates/blog/article_detail.html #}
{% extends "base.html" %}

{% block title %}{{ article.title }}{% endblock %}

{% block content %}
  <h1>{{ article.title }}</h1>
  <p>by {{ article.author.name }}</p>
  <div>{{ article.body }}</div>
{% endblock %}{% endraw %}
```

```mermaid
flowchart TD
  BASE["base.html (blocks: title, content)"] --> CHILD1["article_list.html (extends base)"]
  BASE --> CHILD2["article_detail.html (extends base)"]
```

## How templates are found

With `APP_DIRS=True` (the default), Django searches each app's `templates/`
folder. The convention `app/templates/app/file.html` namespaces templates so
two apps can both have an `index.html`.

> **Practical insight:** DTL **auto-escapes** variables, so `{% raw %}{{ user_input }}{% endraw %}`
> is XSS-safe by default. Only mark output safe with the `safe` filter when you
> are certain it contains trusted HTML.

**Next:** the free CRUD UI - the admin site.
