# Signals

**Signals** let decoupled code react to events elsewhere in Django - "when X
happens, also do Y" - without the sender knowing about the receiver.

## Built-in model signals

The most common are `pre_save`, `post_save`, `pre_delete`, and `post_delete`.

```python
# blog/signals.py
from django.db.models.signals import post_save
from django.dispatch import receiver
from django.contrib.auth.models import User
from .models import Profile


@receiver(post_save, sender=User)
def create_profile(sender, instance, created, **kwargs):
    if created:                       # only on the first save (insert)
        Profile.objects.create(user=instance)
```

`@receiver(post_save, sender=User)` connects the function; `created` is `True`
only when the row was just inserted.

```mermaid
sequenceDiagram
  participant V as View / code
  participant M as Model.save()
  participant S as post_save signal
  participant R as Receiver(s)
  V->>M: user.save()
  M->>S: dispatch post_save(sender=User, created=True)
  S->>R: create_profile(...)
  R-->>S: done
```

## Connecting them at startup

Import your signals in the app's `AppConfig.ready()` so they register when Django
starts:

```python
# blog/apps.py
from django.apps import AppConfig


class BlogConfig(AppConfig):
    name = "blog"

    def ready(self):
        from . import signals   # noqa: F401  (registers the receivers)
```

## Custom signals

You can define and send your own:

```python
import django.dispatch

article_published = django.dispatch.Signal()
# later:  article_published.send(sender=Article, article=instance)
```

> **Practical insight:** signals are powerful but **hide control flow** - it can
> be hard to see *why* something happened. For logic that always runs with a save
> (like creating a related row), prefer overriding `save()` or a service function;
> reserve signals for genuinely cross-cutting, decoupled reactions.

**Next:** making it fast - performance and avoiding N+1 queries.
