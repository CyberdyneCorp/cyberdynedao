
# RNA interference and non-coding RNA

Much of the genome is transcribed into **non-coding RNA** that regulates rather
than encodes protein. **RNA interference (RNAi)** uses small RNAs to silence
genes sequence-specifically. **microRNAs (miRNAs)** are processed by **Drosha**
and **Dicer**, loaded into the **RISC** complex (with **Argonaute**), and guide
it to complementary mRNAs to block translation or trigger degradation.

```mermaid
flowchart LR
  PRI["pri-miRNA"] -->|Drosha| PRE["pre-miRNA"]
  PRE -->|Dicer| DUP["miRNA duplex"]
  DUP -->|load into RISC/Argonaute| RISC["RISC"]
  RISC --> TARGET["Target mRNA: cleavage / repression"]
```

**siRNAs** (often exogenous, e.g. from dsRNA) drive sequence-perfect cleavage and
are a workhorse for **gene knockdown** and a therapeutic modality (siRNA drugs
like patisiran). Other classes include **lncRNAs** (scaffolds, e.g. XIST in
X-inactivation) and **piRNAs** (transposon defence).

Knockdown is dose-dependent: as siRNA/miRNA concentration rises, target protein
falls along a sigmoidal **dose-response** toward a residual floor:

```plot
{"title": "Target knockdown vs small-RNA dose", "xLabel": "log siRNA dose", "yLabel": "remaining target protein", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-1/(1+exp(-(x-5)))", "label": "knockdown", "color": "#16a34a"}]}
```

**Next:** rewriting the genome with CRISPR.
