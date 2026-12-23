# Why Kubernetes?

Docker runs containers on one machine. **Kubernetes (K8s)** runs them across a
fleet — and keeps them running: it restarts crashed containers, reschedules
them when a machine dies, scales them up and down, and rolls out new versions
without downtime.

```mermaid
flowchart TB
  CP[Control plane: API server, scheduler, etcd] --> N1[Node 1]
  CP --> N2[Node 2]
  N1 --> P1[Pod] & P2[Pod]
  N2 --> P3[Pod]
```

- A **cluster** is a set of **nodes** (machines) plus a **control plane** that
  decides what runs where.
- You describe the **desired state** in YAML ("3 replicas of this image"); K8s
  continuously reconciles reality to match it.

That declarative, self-healing model is the whole point.

**Next:** the smallest unit you deploy — Pods, via Deployments.
