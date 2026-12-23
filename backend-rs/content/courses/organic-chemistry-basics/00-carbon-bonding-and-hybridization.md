
# Carbon, bonding and hybridization

Organic chemistry is the chemistry of carbon. Carbon's ground-state
configuration is $1s^2\,2s^2\,2p^2$, giving it four valence electrons and an
electronegativity ($\chi \approx 2.55$) midway in the periodic table, so it forms
strong **covalent** bonds and chains of almost unlimited length (*catenation*).

To explain molecular shape we mix atomic orbitals into equivalent **hybrid**
orbitals:

- **sp³** — four hybrids, tetrahedral, $\approx 109.5^\circ$ (methane, alkanes).
- **sp²** — three hybrids in a plane, $\approx 120^\circ$, with an unhybridized
  $p$ orbital forming a $\pi$ bond (ethene, carbonyls, aromatics).
- **sp** — two hybrids, linear, $180^\circ$, with two $\pi$ bonds (alkynes,
  nitriles).

A single bond is one head-on **$\sigma$** overlap; a double bond is one $\sigma$
plus one side-on **$\pi$**; a triple bond is one $\sigma$ plus two $\pi$. More $s$
character pulls electrons closer to the nucleus, so bonds shorten and strengthen
from sp³ to sp:

```plot
{"title": "Bond strength rises with s-character", "xLabel": "% s-character", "yLabel": "relative C-H bond energy", "xRange": [20, 55], "yRange": [0.9, 1.2], "grid": true, "functions": [{"expr": "0.9 + 0.006*x", "label": "trend", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  C["Carbon 2s,2p"] --> SP3["sp3 tetrahedral 109.5°"]
  C --> SP2["sp2 trigonal 120° + 1 pi"]
  C --> SP["sp linear 180° + 2 pi"]
```

**Next:** turning these atoms into pictures — Lewis structures and resonance.
