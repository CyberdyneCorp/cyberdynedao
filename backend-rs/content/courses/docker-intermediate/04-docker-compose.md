# Docker Compose

Real apps are several containers (web + db + cache). **Compose** declares them
in one YAML file and runs them together.

```yaml
services:
  api:
    build: .
    ports:
      - "3000:3000"
    environment:
      DATABASE_URL: postgres://app:secret@db:5432/app
    depends_on:
      - db
  db:
    image: postgres:16
    environment:
      POSTGRES_PASSWORD: secret
    volumes:
      - pgdata:/var/lib/postgresql/data

volumes:
  pgdata:
```

```bash
docker compose up -d     # build + start everything
docker compose logs -f
docker compose down      # stop + remove (add -v to drop volumes)
```

Compose creates a shared network automatically, so `api` reaches `db` by name.
One file, one command — reproducible local stacks.

**Next:** test what you've learned.
