# Containers and orchestration

A **container** packages an application together with everything it needs
to run - runtime, libraries, config - into one portable, isolated unit.
It runs the same on a laptop, a CI runner, and a production server,
solving "works on my machine." Containers are lighter than virtual
machines: they share the host kernel instead of each carrying a full OS.

You define a container image with a **Dockerfile**:

```dockerfile
# Dockerfile - a reproducible image for a Node app
FROM node:20-alpine        # base image
WORKDIR /app
COPY package*.json ./
RUN npm ci --omit=dev      # install only production deps
COPY . .
EXPOSE 3000
CMD ["node", "server.js"]  # what runs when the container starts
```

`docker build` turns this into an **image** (a versioned artifact you can
push to a registry); `docker run` starts a **container** (a running
instance of the image).

One container is easy. Running *hundreds* across a fleet of machines -
restarting crashed ones, scaling with load, rolling out new versions
without downtime, connecting them - is **orchestration**, and the
standard is **Kubernetes**. You give Kubernetes a **declarative** desired
state and it continuously works to maintain it:

```yaml
# deployment.yaml - "keep 3 replicas of this image running"
apiVersion: apps/v1
kind: Deployment
metadata: { name: web }
spec:
  replicas: 3
  template:
    spec:
      containers:
        - name: web
          image: myregistry/web:1.4.0
```

If a container dies, Kubernetes starts a new one; if a node fails, it
reschedules the work elsewhere; ask for more replicas and it spreads them
across the cluster. It is IaC's idempotent, desired-state idea applied to
running workloads.

```mermaid
graph TD
    DF["Dockerfile"] --> IMG["Build image"]
    IMG --> REG["Push to registry"]
    REG --> K8S["Kubernetes desired state"]
    K8S --> P1["Pod replica"]
    K8S --> P2["Pod replica"]
    K8S --> HEAL["Self heal and scale"]
```

Remember: containers make one app portable and reproducible; orchestration
keeps many of them running the way you declared, automatically.
