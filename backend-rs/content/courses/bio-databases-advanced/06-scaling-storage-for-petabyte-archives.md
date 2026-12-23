
# Scaling storage for petabyte archives

Raw sequencing output grows faster than per-disk capacity, so archives like the
**Sequence Read Archive (SRA)** and ENA hold petabytes. Three strategies tame
this. **Compression**: domain-specific codecs such as **CRAM** store aligned
reads as differences against a reference plus quality bins, shrinking BAM files
by large factors. **Object storage** in the cloud (S3-style) gives effectively
unbounded, durable capacity addressed by key.

```plot
{"title": "Raw vs reference-compressed archive size", "xLabel": "samples (thousands)", "yLabel": "storage (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "raw / BAM", "color": "#dc2626"}, {"expr": "0.3*x", "label": "CRAM (ref-compressed)", "color": "#16a34a"}]}
```

Beyond a single machine, queries go **distributed**: columnar formats
(**Parquet**), data lakes and engines (Spark, BigQuery) scan terabytes in
parallel, and specialised systems index variants (e.g. tile/zarr stores,
Hail) for population-scale genomics.

```mermaid
flowchart LR
  READS["Raw reads (FASTQ)"] --> ALN["Align to reference"]
  ALN --> CRAM["CRAM: reference compression"]
  CRAM --> OBJ["Cloud object storage"]
  OBJ --> ENGINE["Distributed query (Spark / BigQuery)"]
```

A second principle is **move compute to data**: rather than download a petabyte,
researchers run analyses in the cloud beside the archive (the model behind the
NIH STRIDES / cloud platforms and federated networks like GA4GH). The economics
of data gravity, not just algorithms, now shape how large-scale biology is done.

**Next:** AI-era resources — predicted structures and embedding search.
