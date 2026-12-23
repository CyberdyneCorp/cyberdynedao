# Config & Secrets

Keep configuration out of your image. **ConfigMaps** hold non-sensitive config;
**Secrets** hold sensitive values (base64-encoded, and can be encrypted at
rest).

```yaml
apiVersion: v1
kind: ConfigMap
metadata: { name: app-config }
data:
  LOG_LEVEL: "info"
---
apiVersion: v1
kind: Secret
metadata: { name: app-secret }
type: Opaque
stringData:
  DATABASE_PASSWORD: "s3cret"
```

Inject them into a Pod as environment variables (or mounted files):

```yaml
envFrom:
  - configMapRef: { name: app-config }
  - secretRef:    { name: app-secret }
```

Now the same image runs in dev/staging/prod with different config — no rebuild.

**Next:** persistent storage.
