
# Tandem MS (MS/MS) & peptide fragmentation

Measuring a peptide's mass alone rarely identifies it — many sequences share a
mass. **Tandem mass spectrometry (MS/MS)** adds sequence information: a
**precursor** ion is isolated, fragmented, and the masses of its fragments are
recorded as an **MS2** spectrum.

```mermaid
flowchart LR
  A["MS1 survey scan"] --> B["Isolate precursor (m/z)"]
  B --> C["Collision cell (CID/HCD)"]
  C --> D["MS2 fragment spectrum"]
  D --> E["Sequence from mass ladder"]
```

The most common method, **collision-induced dissociation (CID)** (or HCD on
Orbitraps), breaks the amide backbone to give **b-ions** (charge retained on the
N-terminus) and **y-ions** (charge on the C-terminus). Consecutive y-ions differ
by exactly one residue mass, so the spacing between peaks spells out the sequence
— a **mass ladder**. For a residue of monoisotopic mass $m_i$, adjacent y-ions
satisfy:

$$m(y_{n}) - m(y_{n-1}) = m_i$$

Alternative dissociation methods — **ETD/ECD** (electron transfer/capture) — give
c- and z-ions and preserve labile PTMs, complementing CID. Reading the gaps
between fragment peaks is the heart of de novo sequencing.

```plot
{"title": "y-ion ladder (idealized)", "xLabel": "fragment index", "yLabel": "cumulative mass (relative)", "xRange": [0,8], "yRange": [0,8], "grid": true, "functions": [{"expr": "x", "label": "y-ion mass (each step = one residue)", "color": "#2563eb"}]}
```

**Next:** matching spectra to sequences with database search.
