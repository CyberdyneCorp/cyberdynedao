# Production: probes, limits & rollouts

## Health probes

Kubernetes needs to know if your app is alive and ready:

```yaml
livenessProbe:                 # restart the container if this fails
  httpGet: { path: /healthz, port: 8080 }
readinessProbe:                # only send traffic when this passes
  httpGet: { path: /ready, port: 8080 }
```

## Resource requests & limits

```yaml
resources:
  requests: { cpu: "100m", memory: "128Mi" }   # scheduler reserves this
  limits:   { cpu: "500m", memory: "256Mi" }   # capped here
```

Requests drive scheduling and the HPA; limits prevent a noisy neighbour from
starving the node.

## Rollouts

Deployments roll out new versions gradually and can roll back instantly:

```bash
kubectl rollout status deployment/web
kubectl rollout undo deployment/web
```

Pair this with GitOps (Argo CD / Flux) so the cluster's state always matches a
git repo — auditable, reproducible operations.

**Next:** test what you've learned.
