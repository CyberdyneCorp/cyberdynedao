# Authentication & users

Django ships a full **auth system**: a `User` model, login/logout views,
password hashing, sessions, and a permission framework.

## The User model

`django.contrib.auth.models.User` has `username`, `email`, `password` (hashed),
`is_staff`, `is_superuser`, and more.

```python
from django.contrib.auth.models import User

User.objects.create_user("ada", "ada@example.com", "s3cret")  # hashes password
user = User.objects.get(username="ada")
user.check_password("s3cret")   # True
```

## Login and logout

```python
# accounts/urls.py - reuse Django's built-in auth views
from django.contrib.auth import views as auth_views
from django.urls import path

urlpatterns = [
    path("login/", auth_views.LoginView.as_view(), name="login"),
    path("logout/", auth_views.LogoutView.as_view(), name="logout"),
]
```

```mermaid
sequenceDiagram
  participant U as User
  participant L as LoginView
  participant A as authenticate()
  participant S as Session
  U->>L: POST username + password
  L->>A: check credentials
  A-->>L: User or None
  L->>S: login(request, user) sets session cookie
  S-->>U: redirect, now authenticated
```

## Restricting access

```python
from django.contrib.auth.decorators import login_required, permission_required


@login_required
def dashboard(request):
    return render(request, "dashboard.html")


@permission_required("blog.add_article", raise_exception=True)
def create_article(request):
    ...
```

For class-based views, use the mixins `LoginRequiredMixin` and
`PermissionRequiredMixin`:

```python
from django.contrib.auth.mixins import LoginRequiredMixin
from django.views.generic import CreateView


class ArticleCreateView(LoginRequiredMixin, CreateView):
    model = Article
    fields = ["title", "body"]
```

## Permissions and groups

Each model gets `add`, `change`, `delete`, and `view` permissions automatically.
Bundle them into **groups** and assign groups to users via the admin or code:

```python
request.user.has_perm("blog.change_article")   # True / False
request.user.is_authenticated                   # check inside templates too
```

> **Practical insight:** never store or compare raw passwords. Always use
> `create_user`/`set_password` (which hash) and `check_password`. If you need
> extra profile fields, set a **custom user model** early - it is painful to
> change after the first migration.

**Next:** evolving the schema safely - migrations in depth.
