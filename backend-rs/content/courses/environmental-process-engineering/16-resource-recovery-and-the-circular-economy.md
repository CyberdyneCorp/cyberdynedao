# Resource recovery and the circular economy

The final shift is from a **linear** economy - take, make, use, dispose -
to a **circular** one, where materials and energy loop back instead of
becoming waste. A treatment residue is often a resource in the wrong place:
biogas from a digester, nutrients from wastewater, metals from spent
catalyst, heat from a flue.

Common recovery routes:

- **Energy recovery** - **anaerobic digestion** turns organic waste into
  **biogas** (methane) for power; waste heat drives other processes.
- **Material recovery** - recycle metals, plastics, and glass; recover
  **phosphorus** from wastewater as struvite fertilizer.
- **Water reuse** - treat effluent to a quality fit for cooling, irrigation,
  or even potable reuse, cutting fresh-water draw.
- **Industrial symbiosis** - one plant's waste stream is another plant's
  feedstock (the Kalundborg model).

You judge how circular a system is with **recovery and circularity rates**:

```text
Material recovery rate = recovered mass / total waste mass

Total plastic waste = 1000 t/yr
Recovered and recycled = 650 t/yr
Recovery rate = 650 / 1000 = 0.65 -> 65 percent

Energy from anaerobic digestion:
organic waste       = 2000 t/yr
biogas yield        = 120 m3 biogas per tonne
methane content     = 60 percent -> 0.60 volume fraction
energy of methane   = 36 MJ per m3

Methane volume = 2000 * 120 * 0.60 = 144000 m3/yr
Energy         = 144000 * 36 = 5184000 MJ/yr = 5184 GJ/yr recovered
```

```mermaid
graph LR
    WASTE["Process and organic waste"] --> AD["Anaerobic digestion"]
    AD --> BIO["Biogas energy"]
    WASTE --> MAT["Material recovery"]
    MAT --> FEED["Feedstock for another plant"]
    EFF["Treated effluent"] --> REUSE["Water reuse"]
    BIO --> LOOP["Close the loop"]
    FEED --> LOOP
    REUSE --> LOOP
```

Remember: in a circular economy waste is a misplaced resource. Recover
energy, materials, and water, feed one plant's output into another's
input, and measure progress with recovery and circularity rates.
