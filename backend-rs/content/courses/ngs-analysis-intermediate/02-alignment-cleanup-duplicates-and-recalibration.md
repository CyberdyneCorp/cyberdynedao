
# Alignment cleanup: duplicates and recalibration

A raw BAM is not ready for calling. The **GATK Best Practices** pre-processing
removes two systematic biases.

**Duplicate marking** (`MarkDuplicates`, Picard/GATK) flags reads that share
the same fragment start/end as **PCR or optical duplicates**. They are not
independent evidence, so they would falsely inflate confidence in whatever base
they carry; they are marked (FLAG bit set), not deleted, and excluded from
calling.

**Base Quality Score Recalibration (BQSR)** corrects the sequencer's reported
Phred scores, which are often miscalibrated and context-dependent. GATK builds
an empirical model from mismatches at non-variant sites (using a known-variant
mask such as dbSNP) keyed on cycle, sequence context and original quality, then
adjusts each base's $Q$ toward its true error rate. The goal is **calibration**:
bases reported at $Q30$ should actually err 1 in 1000.

```mermaid
flowchart LR
  BAM["Sorted BAM"] --> DUP["MarkDuplicates"]
  DUP --> BQSR["BQSR (model from known sites)"]
  BQSR --> READY["Analysis-ready BAM"]
```

A well-calibrated caller's reported quality matches its observed error rate —
the recalibration target is the diagonal:

```plot
{"title": "Calibration: reported vs empirical quality", "xLabel": "reported Q", "yLabel": "empirical Q", "xRange": [0, 40], "yRange": [0, 40], "grid": true, "functions": [{"expr": "x", "label": "perfect calibration", "color": "#16a34a"}]}
```

**Next:** how variants are actually called.
