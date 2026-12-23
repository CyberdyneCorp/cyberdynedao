# Services & kubectl

Pods are ephemeral and get new IPs when recreated. A **Service** gives a stable
name and address, load-balancing across the matching Pods.

```yaml
apiVersion: v1
kind: Service
metadata:
  name: web
spec:
  selector: { app: web }      # targets pods with this label
  ports:
    - port: 80
      targetPort: 80
  type: ClusterIP             # internal; LoadBalancer for external
```

- **ClusterIP** — reachable only inside the cluster (the default).
- **NodePort / LoadBalancer** — expose externally.

## Everyday kubectl

```bash
kubectl get pods,svc,deploy        # list resources
kubectl describe pod <name>        # detail + events
kubectl logs <pod> -f              # stream logs
kubectl exec -it <pod> -- sh       # shell in
kubectl apply -f manifest.yaml     # create/update from YAML
```

`kubectl apply` is declarative — re-applying converges to the file's state.

**Next:** test what you've learned.
