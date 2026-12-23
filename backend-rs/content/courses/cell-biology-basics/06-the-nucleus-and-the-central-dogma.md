
# The nucleus and the central dogma

The **nucleus** stores the genome as **chromatin** — DNA wound around histone
octamers into **nucleosomes**, the "beads on a string" that compact further into
chromosomes. It is bounded by a double-membrane **nuclear envelope** perforated
by **nuclear pore complexes** that gate macromolecular traffic, and lined by the
**lamina** (intermediate-filament lamins) that gives mechanical shape.

The **central dogma** is the directional flow of sequence information:

```mermaid
flowchart LR
  DNA["DNA"] -->|transcription| RNA["pre-mRNA -> mRNA"]
  RNA -->|export through NPC| CYTO["cytoplasm"]
  CYTO -->|translation at ribosome| PROT["protein"]
```

**Transcription** by RNA polymerase II copies a gene into pre-mRNA, which is
capped, spliced (introns removed) and polyadenylated, then exported. **Translation**
on ribosomes reads codons via tRNA to build a polypeptide. Reverse transcription
(RNA -> DNA) exists in retroviruses but is the exception.

Gene expression is regulated, so transcript and protein levels rise and relax
over time. After a transcriptional pulse, an unstable mRNA decays with
first-order kinetics, $m(t) = m_0 e^{-k t}$:

```plot
{"title": "First-order mRNA decay after a transcription pulse", "xLabel": "time (relative)", "yLabel": "mRNA level", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "m(t) = m0 e^{-kt}", "color": "#2563eb"}]}
```

**Next:** how cells extract usable energy.
