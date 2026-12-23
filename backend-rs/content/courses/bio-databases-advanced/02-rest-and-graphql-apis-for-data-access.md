
# REST and GraphQL APIs for data access

Modern resources expose **web APIs** for programmatic access. A **REST** API
maps resources to URLs and uses HTTP verbs and status codes: `GET
/lookup/id/ENSG00000139618` returns a gene as JSON. You select representations
with the `Accept` header (JSON, XML, FASTA) and read status codes —
`200` OK, `404` not found, `429` too many requests — to handle outcomes
programmatically rather than scraping HTML.

```mermaid
flowchart LR
  CLIENT["Client script"] -->|GET /endpoint| API["REST endpoint"]
  API -->|200 + JSON page| CLIENT
  API -->|429 Too Many Requests| BACKOFF["Wait & retry (backoff)"]
  BACKOFF --> CLIENT
```

Two practical realities dominate. **Pagination**: large result sets arrive in
pages (`limit`/`offset` or cursor tokens), and you must loop until exhausted.
**Rate limiting**: servers cap requests and return `429`; a robust client uses
**exponential backoff**, where the wait between retries grows exponentially to
relieve the server.

```plot
{"title": "Exponential backoff between retries", "xLabel": "retry attempt", "yLabel": "wait (relative units)", "xRange": [0, 8], "yRange": [0, 30], "grid": true, "functions": [{"expr": "exp(0.45*x)", "label": "wait = base * 2^attempt", "color": "#dc2626"}]}
```

**GraphQL** APIs (used by UniProt, RNAcentral and others) let the client ask for
exactly the fields it needs in one typed query, avoiding the over-/under-fetching
of fixed REST endpoints. Both styles share the same disciplines: authenticate
where required, cache responses, and respect the provider's usage policy.

**Next:** making the data itself findable and reusable — the FAIR principles.
