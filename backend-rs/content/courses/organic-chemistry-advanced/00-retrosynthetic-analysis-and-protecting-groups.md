
# Retrosynthetic analysis and protecting groups

Designing a synthesis means working **backward** from the target. E. J. Corey's
**retrosynthetic analysis** breaks a molecule at strategic bonds with the open
arrow ⇒ (a *disconnection*), revealing simpler **synthons** (idealized
fragments) that correspond to real **synthetic equivalents** (reagents). A good
disconnection cuts near functional groups, maximizes convergence, and exploits
known reliable reactions.

Two complementary ideas:

- **Polarity (umpolung):** a carbonyl carbon is naturally electrophilic
  ($a^1$); reversing its polarity (e.g. with a dithiane) gives an acyl anion
  equivalent ($d^1$) for new disconnections.
- **Protecting groups:** when a reagent would attack the wrong functional group,
  mask it temporarily (e.g. acetals for ketones, silyl ethers like TBS for
  alcohols, Boc/Fmoc for amines), do the chemistry, then deprotect.

Synthesis efficiency favours **convergent** routes: assembling fragments in
parallel and joining them late gives far higher overall yield than a long linear
sequence, because yield multiplies per step ($Y_{\text{overall}} = y^n$):

```plot
{"title": "Overall yield decays with step count (per-step y = 0.8)", "xLabel": "number of linear steps", "yLabel": "overall yield (fraction)", "xRange": [1, 12], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "0.8^x", "label": "0.8^n", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  T["Target molecule"] -->|"disconnect (⇒)"| S["Synthons"]
  S --> E["Synthetic equivalents (reagents)"]
  E --> PG["Protect → react → deprotect"]
  PG --> R["Forward synthesis"]
```

**Next:** the catalytic toolbox that makes those disconnections real.
