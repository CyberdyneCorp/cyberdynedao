# Middleware & the request/response lifecycle

**Middleware** is a stack of components that wrap every request and response.
Each one can inspect or modify the request on the way in and the response on the
way out - like layers of an onion around your view.

## The default stack

```python
# settings.py
MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "django.contrib.sessions.middleware.SessionMiddleware",
    "django.middleware.common.CommonMiddleware",
    "django.middleware.csrf.CsrfViewMiddleware",
    "django.contrib.auth.middleware.AuthenticationMiddleware",
    "django.contrib.messages.middleware.MessageMiddleware",
    "django.middleware.clickjacking.XFrameOptionsMiddleware",
]
```

Order matters: request flows **top to bottom** before the view, response flows
**bottom to top** after.

```mermaid
flowchart TD
  REQ["Request"] --> SEC["SecurityMiddleware"]
  SEC --> SESS["SessionMiddleware"]
  SESS --> AUTH["AuthenticationMiddleware"]
  AUTH --> VIEW["View"]
  VIEW --> AUTH2["Auth (response phase)"]
  AUTH2 --> SESS2["Session (response phase)"]
  SESS2 --> SEC2["Security (response phase)"]
  SEC2 --> RESP["Response"]
```

## Writing custom middleware

Modern middleware is a callable factory:

```python
# blog/middleware.py
import time


class TimingMiddleware:
    def __init__(self, get_response):
        self.get_response = get_response       # called once at startup

    def __call__(self, request):
        start = time.monotonic()
        response = self.get_response(request)  # call the next layer / the view
        elapsed = time.monotonic() - start
        response["X-Elapsed-Ms"] = f"{elapsed * 1000:.1f}"
        return response
```

Register it in `MIDDLEWARE`. The code **before** `get_response` runs on the way
in; the code **after** runs on the way out.

## Hooks

Middleware can also define `process_view`, `process_exception`, and
`process_template_response` for finer control over those phases.

> **Practical insight:** middleware runs on **every** request, so keep it cheap
> and avoid per-request database queries there. Put security-sensitive middleware
> (security, session, auth) in the documented order - reordering them can open
> real vulnerabilities.

**Next:** reacting to model events - signals.
