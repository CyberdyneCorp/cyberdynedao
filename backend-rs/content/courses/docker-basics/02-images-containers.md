# Images & containers

```bash
docker pull nginx              # fetch an image from a registry
docker images                  # list local images

docker run -d -p 8080:80 nginx # run detached, map host:container port
docker ps                      # list running containers
docker ps -a                   # include stopped ones

docker logs <id>               # view output
docker exec -it <id> sh        # shell into a running container
docker stop <id> && docker rm <id>
```

- `-d` detaches (runs in the background); `-p 8080:80` exposes the container's
  port 80 on the host's 8080.
- `-it` gives you an interactive terminal.
- Containers are **ephemeral** — when one is removed, changes inside it are
  gone (unless you use a volume — intermediate course).

`docker run` = pull (if needed) + create + start, in one command.

**Next:** building your own image with a Dockerfile.
