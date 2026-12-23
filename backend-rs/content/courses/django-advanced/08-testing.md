# Testing

Django builds on Python's `unittest` with a **`TestCase`** that wraps each test
in a database transaction (rolled back after), plus a **test client** that
simulates requests without a running server.

## Model and ORM tests

```python
# blog/tests.py
from django.test import TestCase
from .models import Author, Article


class ArticleModelTests(TestCase):
    def setUp(self):
        self.author = Author.objects.create(name="Ada", email="ada@x.com")

    def test_str_is_title(self):
        article = Article.objects.create(
            title="Hello", body="...", author=self.author, is_draft=False
        )
        self.assertEqual(str(article), "Hello")

    def test_default_is_draft(self):
        article = Article.objects.create(title="X", body="...", author=self.author)
        self.assertTrue(article.is_draft)
```

## The test client: testing views

```python
from django.test import TestCase
from django.urls import reverse


class ArticleViewTests(TestCase):
    def test_list_page_returns_200(self):
        response = self.client.get(reverse("blog:list"))
        self.assertEqual(response.status_code, 200)
        self.assertTemplateUsed(response, "blog/article_list.html")

    def test_create_requires_login(self):
        response = self.client.get(reverse("blog:create"))
        self.assertEqual(response.status_code, 302)   # redirect to login
```

```mermaid
flowchart LR
  TEST["TestCase"] --> TX["open transaction"]
  TX --> RUN["run test (client.get / ORM)"]
  RUN --> ASSERT["assertions"]
  ASSERT --> ROLLBACK["rollback -> clean DB for next test"]
```

## Fixtures and factories

Load known data with **fixtures** (`loaddata`) or, more commonly, build objects
in code (often with `factory_boy`):

```python
# load from blog/fixtures/articles.json
class WithFixtures(TestCase):
    fixtures = ["articles.json"]
```

## Running tests

```bash
python manage.py test                 # run the whole suite
python manage.py test blog            # one app
python manage.py test blog.tests.ArticleViewTests.test_list_page_returns_200
```

> **Practical insight:** use `setUpTestData` (class-level) instead of `setUp`
> (per-test) for shared read-only objects - it creates them once per class, so
> the suite runs far faster. Every bug fix should ship with a regression test
> that fails before the fix and passes after.

**Next:** shipping it - deployment and security.
