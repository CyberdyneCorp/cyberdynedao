# Perceptual audio coding & masking (MP3/AAC)

Music codecs like **MP3** and **AAC** shrink audio 10× with no audible loss by a
single trick: **don't code what you can't hear.** They exploit psychoacoustic
**masking** — a loud tone raises the hearing threshold around it, hiding quieter
sounds nearby in frequency (and just after in time).

Below, the **masking curve** (dashed) sits above the quiet-threshold; sounds under
it are inaudible and can be discarded or coarsely quantized. Drag the masker:

```plot
{"title": "Masking: a loud tone hides quieter neighbours", "xLabel": "frequency (rel.)", "yLabel": "level (dB)", "xRange": [0, 10], "yRange": [0, 80], "controls": [{"name": "fm", "range": [3, 7], "value": 5, "label": "masker frequency"}], "functions": [{"expr": "10 + 0.6*(x-3)^2", "label": "quiet threshold", "color": "#94a3b8"}, {"expr": "60 - 14*(x-fm)^2", "label": "masking threshold", "color": "#dc2626"}], "points": [{"xExpr": "fm", "y": 60, "label": "masker", "color": "#2563eb", "size": 7}]}
```

The encoder block diagram:

```mermaid
flowchart LR
  IN["PCM audio"] --> FB["Filter bank (MDCT, sub-bands)"]
  IN --> PSY["Psychoacoustic model (masking thresholds)"]
  PSY -->|bits per band| QUANT["Quantize + allocate bits"]
  FB --> QUANT
  QUANT --> HUFF["Entropy / Huffman coding"]
  HUFF --> BIT["Bitstream (MP3 / AAC)"]
```

Quantization noise is shaped to stay *below* the masking threshold in every band,
so the discarded information is — by design — inaudible. AAC improves on MP3 with
a better filter bank and tools; **Opus** unifies speech and music coding for the
web. The decoder just reverses the chain. The lesson: perceptual coding spends
bits where the **ear** can tell, not where the **signal** has energy.

**Next:** turning audio into words.
