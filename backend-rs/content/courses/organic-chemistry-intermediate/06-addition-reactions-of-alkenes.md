
# Addition reactions of alkenes

The electron-rich $\pi$ bond of an alkene is a nucleophile that adds
electrophiles. In **electrophilic addition** (e.g. HX, H₂O/H⁺), the
electrophile adds first to give the *more stable carbocation*, so the nucleophile
ends up on the more substituted carbon — **Markovnikov's rule** ("the rich get
richer," H goes to the carbon with more H's).

Key additions:

- **Hydrohalogenation (HX):** Markovnikov; with peroxides, HBr adds
  *anti*-Markovnikov by a radical chain.
- **Acid-catalysed hydration / oxymercuration:** Markovnikov –OH, no
  rearrangement for oxymercuration.
- **Hydroboration–oxidation (BH₃ then H₂O₂/OH⁻):** *anti*-Markovnikov, *syn*
  addition.
- **Halogenation (Br₂):** *anti* addition via a bromonium ion.

Regioselectivity is set by carbocation stability, which rises with substitution
(hyperconjugation and induction). The Markovnikov preference for the more
substituted cation can be read straight off a stability curve:

```plot
{"title": "Carbocation stability vs substitution drives Markovnikov", "xLabel": "alkyl substituents on C+", "yLabel": "relative cation stability", "xRange": [0, 3], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "x/(x+0.5)", "label": "stability", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  AL["Alkene (pi nucleophile)"] -->|"E+ adds"| CC["More stable carbocation"]
  CC -->|"Nu- traps"| MK["Markovnikov product"]
  AL -->|"BH3 / radical HBr"| AM["anti-Markovnikov product"]
```

**Next:** the carbonyl group and aromatic reactivity.
