# Governance, privacy & cost

At scale, *running* pipelines is only half the job; **governing** the data — and
its **cost** — is what keeps a platform trustworthy, legal, and affordable.

**Data governance** — making data discoverable, understood, and trusted:

- **Catalog & metadata** — a searchable inventory (tables, owners, descriptions)
  so people can **find** data and know what it means. (DataHub, Amundsen, Unity
  Catalog.)
- **Lineage** — track where each dataset **came from** and what depends on it.
  Essential for **impact analysis** ("if I change this column, what breaks?") and
  debugging bad numbers back to their source.
- **Data contracts** — explicit, enforced agreements on the **schema and
  semantics** a producer guarantees, so upstream changes don't silently break
  downstream consumers.

**Privacy & compliance** — handling personal data responsibly (and legally —
**GDPR, CCPA**):

- **PII** (personally identifiable information) must be identified and protected:
  **masking/tokenization**, **encryption** (at rest and in transit), and **access
  controls** (least privilege — who can see raw vs aggregated data).
- **Right to be deleted** — regulations require deleting a user's data on request,
  which is why **lakehouse delete/MERGE** matters (append-only files couldn't
  comply).
- **Retention & audit** — keep data only as long as needed; log who accessed what.

**Cost** — cloud data systems bill for **storage**, **compute** (per query/scan),
and **data transfer (egress)**, and bills balloon silently:

- **Partition & prune** so queries scan **less** data (the biggest lever —
  columnar + partition pruning + predicate pushdown).
- **Right-size file formats** (Parquet, sensible file sizes — see the small-files
  problem next) and **compress**.
- **Lifecycle storage** — move cold data to cheaper tiers; drop temp/intermediate
  data.
- **Monitor spend** per pipeline/query; a single unpartitioned full-table scan run
  hourly can cost a fortune.

The maturity signal: a great data platform isn't just fast — it's **governed**
(findable, documented, lineage-tracked), **compliant** (PII protected, deletable,
audited), and **cost-aware** (scan less, store smart). These "unglamorous"
concerns are exactly what separate a hobby pipeline from a production data
platform.
