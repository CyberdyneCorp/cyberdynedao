
# FAIR principles & open science

The **FAIR** principles (*Wilkinson et al., 2016*, *Scientific Data*) define
what makes data and software genuinely reusable — by machines as well as people:

```mermaid
flowchart TB
  F[Findable: persistent ID + rich metadata] --> A[Accessible: open protocol, metadata persists]
  A --> I[Interoperable: shared vocabularies, standard formats]
  I --> R[Reusable: clear licence + provenance]
```

- **Findable** — a DOI and indexed metadata so the object can be located.
- **Accessible** — retrievable by a standard, open protocol (HTTP, with
  authentication where needed); metadata stays available even if the data is
  restricted.
- **Interoperable** — uses community standards and controlled vocabularies/
  ontologies, so different datasets combine.
- **Reusable** — a clear licence, detailed provenance, and domain-relevant
  metadata.

FAIR is **not** the same as "open": sensitive data can be FAIR while access is
controlled. The principles also apply to **software** (FAIR4RS): cite code with
a DOI (Zenodo's GitHub integration mints one per release), include a
`CITATION.cff` file, and version it semantically. Funders and journals
increasingly *require* FAIR data and software, making these skills directly
career-relevant.

**Next:** capturing computational provenance.
