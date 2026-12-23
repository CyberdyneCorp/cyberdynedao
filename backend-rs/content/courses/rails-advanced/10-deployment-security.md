# Deployment & security

Shipping Rails means running it under a production web server, managing secrets,
and keeping the security defaults switched on.

## Puma: the application server

Rails runs on **Puma**, a multi-threaded (and optionally multi-process) server,
configured in `config/puma.rb`. In front of it you typically put Nginx (or a
platform's load balancer) for TLS and static files.

```ruby
# config/puma.rb (essentials)
workers Integer(ENV.fetch("WEB_CONCURRENCY", 2))    # processes
threads 5, 5                                          # threads per process
preload_app!
```

## Encrypted credentials

Secrets (API keys, the secret key base) go in an **encrypted** file, not in the
repo. Rails encrypts `config/credentials.yml.enc` with `config/master.key`.

```bash
# Edit secrets (decrypts in your editor, re-encrypts on save):
bin/rails credentials:edit
```

```ruby
# config/credentials.yml.enc (decrypted view)
secret_key_base: 3a1f...        # generated for you
aws:
  access_key_id: AKIA...
  secret_access_key: ...
```

```ruby
# Read them anywhere:
Rails.application.credentials.aws[:access_key_id]
```

> **Never commit `master.key`.** It's gitignored by default; provide it in
> production via the `RAILS_MASTER_KEY` environment variable. Lose it and you
> lose access to every secret in the file.

## The security defaults to keep on

```mermaid
flowchart LR
  Req["incoming request"] --> CSRF["CSRF token check (forms)"]
  CSRF --> SP["strong params (mass-assignment guard)"]
  SP --> SQL["bound params (SQL-injection safe)"]
  SQL --> Action["controller action"]
```

- **CSRF protection** - `protect_from_forgery` is on by default; `form_with`
  injects the token, and `csrf_meta_tags` exposes it to Turbo/JS. (API-only apps
  use token/JWT auth instead of cookies.)
- **Strong parameters** - always `require`/`permit`; never mass-assign raw params.
- **SQL injection** - use bound parameters (`where("price > ?", x)`), never string
  interpolation.
- **Force HTTPS** - `config.force_ssl = true` in production.
- **Escaping** - ERB auto-escapes output; only use `raw`/`html_safe` on content
  you fully trust.

## A typical deploy

```bash
# Precompile assets, run migrations, then boot Puma:
RAILS_ENV=production bin/rails assets:precompile
RAILS_ENV=production bin/rails db:migrate
RAILS_ENV=production bin/rails server
```

Modern options: **Kamal** (Rails' own Docker-based deploy tool), Heroku, Fly.io,
or a PaaS. Whatever the host, the checklist is the same: set `RAILS_MASTER_KEY`,
run migrations, precompile assets, run multiple Puma workers, and put TLS in
front.

> **Production is a config, not a hope.** Set `config.force_ssl`, real database
> pooling, log levels, and a `WEB_CONCURRENCY` that matches your CPU. Run the
> **brakeman** gem in CI to catch security regressions before they ship.

**Next:** the final check.
