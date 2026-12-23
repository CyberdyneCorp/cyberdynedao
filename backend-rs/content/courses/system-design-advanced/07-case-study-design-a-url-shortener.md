# Case study: design a URL shortener

Let's assemble everything into one design — a TinyURL-style service. This is the
canonical interview/warm-up because it touches estimation, APIs, data modelling,
caching, and scale.

**1. Requirements.** *Functional:* create a short code for a long URL; redirect a
short code to the long URL; (optional) custom aliases, expiry, click analytics.
*Non-functional:* very **read-heavy** (redirects ≫ creations), **low-latency**
redirects, **high availability** (a dead shortener breaks every link), links
**durable** for years.

**2. Estimate.** Say 100M new URLs/month ≈ ~40 writes/s; at 100:1 reads that's
~4,000 redirects/s (peak higher). Over 5 years ≈ 6B URLs. 6B fits in **7
characters** of base62 (62⁷ ≈ 3.5 trillion), so short codes are tiny — storage is
modest (a few TB), but **read QPS and latency** dominate the design.

**3. API.** `POST /urls {long_url}` → `{short_code}`; `GET /{short_code}` → `301`
redirect to the long URL.

**4. Data model.** A key-value mapping `short_code → long_url` (+ created_at,
expiry, owner). Key-value access, no joins → a **NoSQL/KV store** shards cleanly
by `short_code`.

**5. Generating the code.** Either a **counter → base62 encode** (needs a
distributed unique counter — a range-allocator service hands each app server a
block of IDs to avoid coordination per request), or **hash the URL and take 7
chars** (handle the rare collision by retrying). The ID-block approach avoids
hot-counter contention.

**6. Make redirects fast.** Redirects are the hot path → **cache aggressively**:
the `code → url` map is immutable, so a cache (Redis) with a high hit-rate serves
most redirects from RAM, and a **CDN/edge** can cache the 301 itself. The database
is the source of truth behind the cache.

**7. Scale & resilience.** Stateless app servers behind a **load balancer**;
**sharded** KV store (by code) with **replication** for durability/availability;
**multi-region + anycast** so redirects are fast worldwide; analytics done
**asynchronously** via a **queue** (don't slow the redirect to count a click).

Notice every building block from this track appears — estimation sized it,
caching and the CDN made it fast, sharding and replication made it scale and
survive, and a queue kept the hot path lean. That's system design: **the right
boxes, connected for the requirements.**
