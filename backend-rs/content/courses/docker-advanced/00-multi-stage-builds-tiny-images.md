# Multi-stage builds & tiny images

A build needs compilers and dev tools; the final image shouldn't ship them. A
**multi-stage build** compiles in one stage and copies only the artifact into a
minimal runtime stage.

```dockerfile
# stage 1: build
FROM golang:1.22 AS build
WORKDIR /src
COPY . .
RUN CGO_ENABLED=0 go build -o /app ./cmd/server

# stage 2: runtime (tiny, no toolchain)
FROM gcr.io/distroless/static
COPY --from=build /app /app
ENTRYPOINT ["/app"]
```

- `COPY --from=build` pulls just the binary from the earlier stage.
- A **distroless** or `alpine`/`slim` base drops the shell and package
  manager — images go from ~800MB to a few MB.
- Smaller images pull faster, start faster, and have a smaller attack surface.

Add a `.dockerignore` so build context stays small and secrets don't leak in.

**Next:** security hardening.
