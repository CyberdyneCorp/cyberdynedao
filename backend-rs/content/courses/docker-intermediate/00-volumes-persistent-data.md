# Volumes & persistent data

Containers are ephemeral — delete one and its filesystem changes vanish.
**Volumes** store data outside the container's lifecycle.

```bash
docker volume create pgdata
docker run -d -v pgdata:/var/lib/postgresql/data postgres   # named volume

docker run -v $(pwd)/site:/usr/share/nginx/html nginx       # bind mount
```

- A **named volume** is managed by Docker — best for databases.
- A **bind mount** maps a host folder into the container — great for live-
  reloading source in development.

The same `-v host:container` syntax works for both; data survives container
restarts and removals.

**Next:** how containers talk to each other.
