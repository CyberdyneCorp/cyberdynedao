# RBAC & security

**Role-Based Access Control** governs who (and which Pods) can do what.

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata: { namespace: app, name: pod-reader }
rules:
  - apiGroups: [""]
    resources: ["pods"]
    verbs: ["get", "list", "watch"]
---
kind: RoleBinding
apiVersion: rbac.authorization.k8s.io/v1
metadata: { namespace: app, name: read-pods }
subjects:
  - kind: ServiceAccount
    name: my-app
roleBinding: {}        # binds the Role to the ServiceAccount
```

- A **ServiceAccount** is a Pod's identity; grant it the **least privilege** it
  needs.
- **NetworkPolicies** restrict which Pods can talk to which — default-deny, then
  allow only what's required.
- Add **Pod Security Standards** (non-root, no privilege escalation) and keep
  secrets in a real secret store.

**Next:** running reliably in production.
