# Deploying & scaling web apps

Shipping is a feature too. Getting a web app to users reliably and keeping it fast
under load pulls together the whole stack.

**The delivery pipeline (CI/CD):**

- **CI (Continuous Integration)** — on every push, automatically **build, lint,
  type-check, and test**. Catch breakage before it merges (you've seen this on
  this very platform).
- **CD (Continuous Delivery/Deployment)** — automatically deploy passing builds.
  Use **safe rollout** strategies — **blue-green** (switch traffic between two
  environments) or **canary** (send a small % of traffic to the new version
  first) — so a bad release is caught and rolled back fast.

**Where it runs:**

- **Static frontends** → a CDN/static host (Vercel, Netlify, Cloudflare Pages) —
  cheap, global, fast.
- **Backends** → containers (**Docker**) orchestrated (Kubernetes) or a PaaS;
  **serverless** functions for spiky/event workloads.

**Scaling the stack** reuses System Design directly:

- **Stateless app servers** behind a **load balancer** → scale out horizontally;
  keep **sessions** in Redis/JWT, **files** in object storage, so any server
  handles any request.
- **Cache** hot data (Redis) and **CDN** static/edge content.
- **Scale the database** last and carefully — read replicas, then sharding;
  it's the hardest tier (Databases/System Design tracks).
- **Autoscale** on load; design for **graceful degradation** under spikes.

**Operate what you ship — observability:**

- **Logs** (structured), **metrics** (latency, error rate, throughput,
  saturation), and **distributed tracing** to follow a request across services.
- **Alerting** on **SLOs/error budgets** (System Design), plus real-user
  monitoring of the **Core Web Vitals**.

The throughline of advanced web development: a great app isn't just well-coded,
it's **fast (performance + caching + CDN)**, **safe (the security model)**,
**resilient (stateless, redundant, observable)**, and **continuously deliverable**.
Those properties — not any single framework — are what make web software
production-grade.
