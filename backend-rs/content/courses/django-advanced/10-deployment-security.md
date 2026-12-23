# Deployment & security

Production Django is *not* `runserver`. You run your app behind a real WSGI/ASGI
server and a web server, with security settings locked down.

## WSGI vs. ASGI

- **WSGI** (`wsgi.py`) - the classic synchronous interface; run with **gunicorn**
  or uWSGI.
- **ASGI** (`asgi.py`) - the async interface for WebSockets and async views; run
  with **uvicorn** or **daphne**.

```mermaid
flowchart LR
  CLIENT["Client"] --> NGINX["nginx (TLS, static files)"]
  NGINX --> GUNICORN["gunicorn (WSGI workers)"]
  GUNICORN --> DJANGO["Django app (wsgi.py)"]
  DJANGO --> DB["PostgreSQL"]
  NGINX --> STATIC["/static, /media (served directly)"]
```

## Running with gunicorn

```bash
pip install gunicorn
gunicorn mysite.wsgi:application --workers 3 --bind 0.0.0.0:8000
python manage.py collectstatic --noinput   # gather static for nginx/CDN
python manage.py migrate --noinput          # apply migrations on deploy
```

## The production security checklist

```python
# settings.py (production)
DEBUG = False                                  # never True in production
ALLOWED_HOSTS = ["example.com"]                # required when DEBUG=False
SECRET_KEY = os.environ["DJANGO_SECRET_KEY"]   # from the environment, kept secret

SECURE_SSL_REDIRECT = True                     # force HTTPS
SESSION_COOKIE_SECURE = True
CSRF_COOKIE_SECURE = True
SECURE_HSTS_SECONDS = 31536000                 # tell browsers HTTPS-only
SECURE_HSTS_INCLUDE_SUBDOMAINS = True
SECURE_PROXY_SSL_HEADER = ("HTTP_X_FORWARDED_PROTO", "https")
```

Django can audit this for you:

```bash
python manage.py check --deploy     # warns about insecure settings
```

## Why each setting matters

- **`DEBUG = False`** - with `DEBUG=True`, errors leak your settings, source, and
  SQL to anyone who triggers them. This is the #1 production mistake.
- **`ALLOWED_HOSTS`** - blocks Host-header attacks; Django refuses requests for
  hosts not in the list.
- **`SECRET_KEY`** - signs sessions and tokens. If it leaks, sessions can be
  forged - keep it out of source control and rotate it if exposed.
- **Secure cookies + HTTPS** - stop session cookies and CSRF tokens from being
  sniffed or sent over plain HTTP.

> **Practical insight:** treat deployment as code. Run `migrate` and
> `collectstatic` on every release, keep secrets in the environment, and run
> `manage.py check --deploy` in CI so an insecure setting fails the build before
> it reaches production.

**Next:** the final check.
