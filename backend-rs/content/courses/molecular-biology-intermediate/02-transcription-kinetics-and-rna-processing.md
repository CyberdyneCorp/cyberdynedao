
# Transcription kinetics and RNA processing

Transcription has three phases. In **initiation**, RNA polymerase (Pol II for
mRNA in eukaryotes) and **general transcription factors** assemble at the
promoter (e.g. the **TATA box**) and form the pre-initiation complex. In
**elongation** the polymerase moves along the template at ~20–80 nt/s. In
**termination** the transcript is released.

```mermaid
flowchart LR
  PROM["Promoter + TFs"] --> INIT["Initiation: PIC assembly"]
  INIT --> ELONG["Elongation (Pol II)"]
  ELONG --> TERM["Termination + release"]
  ELONG --> CAP["5' cap"]
  ELONG --> SPL["Splicing (spliceosome)"]
  ELONG --> POLYA["3' cleavage + poly-A"]
```

Eukaryotic **pre-mRNA processing** happens co-transcriptionally: a 5' cap aids
stability and ribosome loading; the **spliceosome** removes introns at GU...AG
boundaries; and cleavage plus **polyadenylation** define the 3' end.
**Alternative splicing** lets one gene encode many protein isoforms.

If transcript synthesis runs at a constant rate $k_s$ while the mRNA degrades at
rate $k_d$, the steady-state level rises and saturates toward $k_s/k_d$:

```plot
{"title": "mRNA accumulation to steady state", "xLabel": "time (relative)", "yLabel": "mRNA level (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "approach to k_s/k_d", "color": "#2563eb"}]}
```

**Next:** the mechanics of the ribosome.
