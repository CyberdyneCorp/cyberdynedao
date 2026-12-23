
# FASTQ and Phred quality scores

A sequencer emits reads as **FASTQ**: four lines per read — an `@`-prefixed
**identifier**, the **sequence**, a `+` separator, and a **quality** string of
the same length. Each quality character encodes a **Phred score** $Q$ via
ASCII offset 33 (Phred+33): the character value minus 33 gives $Q$.

The Phred score links to the probability $P$ that the base call is wrong:

$$Q = -10 \log_{10}(P) \qquad\Longleftrightarrow\qquad P = 10^{-Q/10}$$

So $Q20$ means a 1-in-100 error, $Q30$ means 1-in-1000, and $Q40$ means
1-in-10,000. Most analyses treat $Q\ge30$ as high confidence. Paired-end
sequencing produces two FASTQ files (R1, R2) whose reads share an identifier;
the **insert size** is the distance spanned by the pair.

```mermaid
flowchart TB
  L1["@read_id  (identifier)"] --> L2["ACGTACGTACGT  (sequence)"]
  L2 --> L3["+  (separator)"]
  L3 --> L4["IIIIFFFF####  (Phred+33 quality)"]
```

Error probability falls exponentially as $Q$ rises — a small Phred gain is a
large reliability gain:

```plot
{"title": "Phred score vs error probability", "xLabel": "Phred Q score", "yLabel": "error probability P", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "P = 10^(-Q/10)", "color": "#dc2626"}]}
```

**Next:** running QC on raw reads.
