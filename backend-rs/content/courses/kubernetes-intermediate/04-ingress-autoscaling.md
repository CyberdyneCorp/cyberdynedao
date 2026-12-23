# Ingress & autoscaling

## Ingress

A `LoadBalancer` Service per app is expensive. An **Ingress** is one HTTP entry
point that routes by host/path to many Services (handled by an ingress
controller like NGINX or Traefik):

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata: { name: site }
spec:
  rules:
    - host: app.example.com
      http:
        paths:
          - path: /
            pathType: Prefix
            backend:
              service: { name: web, port: { number: 80 } }
```

## Horizontal Pod Autoscaler

The **HPA** adds/removes Pod replicas based on load (needs resource requests
set):

```bash
kubectl autoscale deployment web --cpu-percent=70 --min=2 --max=10
```

CPU above 70% → scale out; load drops → scale back in. Use **namespaces** to
isolate teams/environments within one cluster.

**Next:** test what you've learned.
