
# Trimming and filtering reads

QC findings drive **read processing**. Tools such as **Trimmomatic**,
**cutadapt** and **fastp** perform three jobs: remove **adapter** sequence,
trim **low-quality** bases (often from the 3' end), and **discard** reads that
become too short or too poor. fastp is popular because it also does adapter
auto-detection and emits its own QC report in one pass.

A common quality-trim rule uses a **sliding window**: scan a window (e.g. 4 bp)
and cut once its mean Phred falls below a threshold (e.g. Q20). For paired-end
data, keep R1 and R2 **synchronized** — if one mate is dropped, its partner
becomes an unpaired "orphan." Over-trimming is a real risk: aggressive cuts
shorten reads, hurt mappability, and can bias coverage, so trim only as much as
the QC report justifies.

```mermaid
flowchart LR
  RAW["Raw reads"] --> AD["Remove adapters"]
  AD --> QT["Quality trim (sliding window)"]
  QT --> LEN["Drop too-short reads"]
  LEN --> CLEAN["Cleaned, paired reads"]
```

There is a sweet spot: as you raise the quality threshold, mean retained
quality rises but the fraction of bases kept falls — yield and quality trade
off:

```plot
{"title": "Fraction of bases retained vs trim stringency", "xLabel": "quality threshold Q", "yLabel": "fraction of bases kept", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(x/28)^6)", "label": "bases kept", "color": "#16a34a"}]}
```

**Next:** coverage and sequencing depth.
