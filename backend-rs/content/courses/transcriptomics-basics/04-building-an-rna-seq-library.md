
# Building an RNA-seq library

To sequence RNA we must convert it into a DNA library compatible with an
Illumina (or similar) sequencer. The standard short-read workflow is:

1. **RNA selection** — either **poly(A) selection** (oligo-dT capture of mRNA)
   or **rRNA depletion** (e.g. RiboZero), which also retains non-polyadenylated
   and degraded RNA.
2. **Fragmentation** of RNA into ~200–400 nt pieces.
3. **Reverse transcription** to **cDNA**, sometimes with strand marking (dUTP
   method) to preserve **strandedness**.
4. **Adapter ligation** and **PCR amplification** to add sequencing handles and
   indices.

```mermaid
flowchart LR
  RNA["Total RNA"] --> SEL["polyA select / rRNA deplete"]
  SEL --> FRAG["Fragment"]
  FRAG --> CDNA["Reverse-transcribe to cDNA"]
  CDNA --> ADAPT["Ligate adapters + PCR"]
  ADAPT --> SEQ["Sequence"]
```

PCR is a double-edged step: it lets us sequence tiny inputs but introduces
**duplicates** and amplification bias. The number of distinct molecules captured
saturates as we sequence deeper — a key reason why **library complexity** limits
how much extra depth helps:

```plot
{"title": "Distinct molecules saturate with sequencing depth", "xLabel": "reads sequenced (relative)", "yLabel": "unique molecules detected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "unique molecules", "color": "#16a34a"}]}
```

**Next:** how raw reads turn into a count matrix.
