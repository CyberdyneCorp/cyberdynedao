
# Carbonyl and aromatic chemistry

The **carbonyl** (C=O) is polarized $\delta^+$ at carbon, $\delta^-$ at oxygen,
making the carbon electrophilic. Two master patterns:

- **Nucleophilic addition** (aldehydes/ketones): Nu attacks C, O picks up the
  electrons. Gives alcohols (with hydride/Grignard), hemiacetals/acetals (with
  alcohols), imines (with amines).
- **Nucleophilic acyl substitution** (acid derivatives): addition then expulsion
  of a leaving group, interconverting acyl halides → anhydrides → esters →
  amides (downhill only). The **α-carbon** is also acidic (enol/enolate
  chemistry: aldol, Claisen).

**Aromatic** rings satisfy **Hückel's rule** — planar, cyclic, fully conjugated,
with $4n+2$ $\pi$ electrons (benzene: 6). They react not by addition but by
**electrophilic aromatic substitution (EAS)**, preserving aromaticity.
Substituents already on the ring direct the incoming electrophile: activating
o/p-directors (–OH, –NH₂, alkyl) speed it up; deactivating m-directors (–NO₂,
–C=O) slow it. Reaction rate tracks the substituent's electron donation:

```plot
{"title": "EAS rate vs ring electron density (donor→acceptor)", "xLabel": "substituent donating power", "yLabel": "relative EAS rate", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "EAS rate", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  CO["Carbonyl C=O"] --> ADD["Aldehyde/ketone: nucleophilic addition"]
  CO --> ACYL["Acid derivative: acyl substitution"]
  AR["Aromatic ring (4n+2 pi)"] --> EAS["Electrophilic aromatic substitution"]
  EAS --> DIR["o/p-director activates; m-director deactivates"]
```

**Next:** the three-dimensional world — stereochemistry.
