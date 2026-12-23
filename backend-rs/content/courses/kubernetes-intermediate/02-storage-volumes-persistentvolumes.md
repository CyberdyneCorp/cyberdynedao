# Storage: volumes & PersistentVolumes

A Pod's filesystem dies with it. For data that must survive, Kubernetes
separates the **request** from the **supply**:

- a **PersistentVolume (PV)** is a piece of storage in the cluster;
- a **PersistentVolumeClaim (PVC)** is a Pod's request for storage;
- a **StorageClass** provisions PVs automatically (dynamic provisioning).

```yaml
apiVersion: v1
kind: PersistentVolumeClaim
metadata: { name: data }
spec:
  accessModes: ["ReadWriteOnce"]
  resources:
    requests: { storage: 5Gi }
```

Mount the claim in a Pod:

```yaml
volumes:
  - name: data
    persistentVolumeClaim: { claimName: data }
```

For stateful apps with stable identity (databases), use a **StatefulSet** with
per-Pod PVCs rather than a plain Deployment.

**Next:** exposing and scaling apps.
