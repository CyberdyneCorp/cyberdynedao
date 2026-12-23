# Pods, Deployments & ReplicaSets

- A **Pod** is the smallest deployable unit — one (or a few tightly-coupled)
  containers sharing a network and storage. Pods are disposable.
- A **Deployment** manages Pods for you: it creates a **ReplicaSet** that keeps
  N identical Pods running and handles rolling updates.

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
spec:
  replicas: 3
  selector:
    matchLabels: { app: web }
  template:
    metadata:
      labels: { app: web }
    spec:
      containers:
        - name: web
          image: nginx:1.27
          ports:
            - containerPort: 80
```

```bash
kubectl apply -f web.yaml
kubectl get pods            # three web-... pods
kubectl scale deployment/web --replicas=5
```

Delete a Pod and the Deployment immediately recreates it — that's self-healing.

**Next:** giving Pods a stable address with Services.
