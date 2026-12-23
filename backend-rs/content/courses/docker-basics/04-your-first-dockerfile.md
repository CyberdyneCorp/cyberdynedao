# Your first Dockerfile

A **Dockerfile** is a recipe that builds an image, layer by layer.

```dockerfile
FROM node:20-slim          # base image
WORKDIR /app               # working directory inside the image
COPY package*.json ./      # copy dependency manifests first (caching!)
RUN npm install            # install deps as a layer
COPY . .                   # then copy the rest of the source
EXPOSE 3000
CMD ["node", "server.js"]  # the process to run on start
```

Build and run it:

```bash
docker build -t myapp:1.0 .
docker run -p 3000:3000 myapp:1.0
```

- Each instruction creates a cached **layer**; Docker reuses unchanged layers,
  so copying `package.json` before the source means `npm install` only re-runs
  when dependencies change.
- `CMD` is the default command; `RUN` executes at build time.

**Next:** test what you've learned.
