# Networking

Each container gets its own network namespace. Docker **networks** let
containers find and talk to each other by name.

```bash
docker network create appnet
docker run -d --name db --network appnet postgres
docker run -d --name api --network appnet myapi
```

On a user-defined network, containers resolve each other by **container name**
as a hostname — the `api` container reaches the database at `db:5432`, no IPs
needed.

- `-p 8080:80` publishes a port to the **host** (outside world).
- Containers on the same network reach each other **without** publishing ports.

Keeping internal services off published ports (only the gateway is exposed) is
a simple, strong security default.

**Next:** wiring it all together with Compose.
