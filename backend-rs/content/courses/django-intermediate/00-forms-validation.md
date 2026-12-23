# Forms & validation

Django **forms** render HTML inputs, parse submitted data, and **validate** it -
in one place. There are two kinds: `forms.Form` (standalone) and
`forms.ModelForm` (tied to a model).

## A ModelForm

```python
# blog/forms.py
from django import forms
from .models import Article


class ArticleForm(forms.ModelForm):
    class Meta:
        model = Article
        fields = ["title", "body", "is_draft"]

    def clean_title(self):
        title = self.cleaned_data["title"]
        if "spam" in title.lower():
            raise forms.ValidationError("Title may not contain 'spam'.")
        return title
```

`ModelForm` builds fields automatically from the model. `clean_<field>` methods
validate individual fields; a `clean()` method validates across fields.

## Handling a form in a view

```python
from django.shortcuts import redirect, render
from .forms import ArticleForm


def article_create(request):
    if request.method == "POST":
        form = ArticleForm(request.POST)
        if form.is_valid():                     # runs all validation
            form.save()                         # ModelForm writes the row
            return redirect("blog:list")
    else:
        form = ArticleForm()                    # empty form for GET
    return render(request, "blog/article_form.html", {"form": form})
```

```mermaid
flowchart TD
  GET["GET request"] --> EMPTY["render empty form"]
  POST["POST request"] --> BIND["form = ArticleForm(request.POST)"]
  BIND --> VALID{"form.is_valid()?"}
  VALID -->|yes| SAVE["form.save() -> redirect"]
  VALID -->|no| ERRORS["re-render with errors"]
```

## Rendering the form

```html+django
{% raw %}<form method="post">
  {% csrf_token %}
  {{ form.as_p }}
  <button type="submit">Save</button>
</form>{% endraw %}
```

The `{% raw %}{% csrf_token %}{% endraw %}` tag is **required** for POST forms -
Django rejects unprotected POSTs to prevent cross-site request forgery.

> **Practical insight:** the **POST-redirect-GET** pattern (redirect after a
> successful POST) stops the browser re-submitting the form on refresh. Always
> redirect after `save()`, never render directly.

**Next:** writing less view code - class-based views.
