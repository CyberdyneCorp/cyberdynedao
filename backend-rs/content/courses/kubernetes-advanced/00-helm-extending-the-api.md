# Helm & extending the API

## Helm — the package manager

Real apps are many manifests. **Helm** packages them into a templated, version-
ed **chart** you install with one command:

```bash
helm repo add bitnami https://charts.bitnami.com/bitnami
helm install mydb bitnami/postgresql --set auth.password=secret
helm upgrade mydb bitnami/postgresql --set primary.persistence.size=20Gi
helm rollback mydb 1
```

Values (`values.yaml` / `--set`) parameterise the same chart across
environments.

## Operators & CRDs

You can teach Kubernetes new object types with **Custom Resource Definitions
(CRDs)**, and an **operator** is a controller that reconciles them — encoding
operational know-how (e.g. "a `PostgresCluster` resource that manages backups
and failover"). It's the same desired-state pattern, extended to your own
domain.

**Next:** access control with RBAC.
