
# Induced fit and conformational selection

The rigid "lock and key" picture is incomplete: proteins are flexible. Two
limiting models describe how a complex forms.

In **induced fit**, the ligand binds a dominant protein conformation and *then*
the protein reshapes its pocket to optimise contacts. In **conformational
selection**, the protein already samples a rare binding-competent conformation in
its ensemble, and the ligand simply *selects* and stabilises it, shifting the
equilibrium toward that state. Real systems usually mix both.

```mermaid
flowchart LR
  subgraph Induced fit
    A["R (open) + L"] --> B["R·L loose"] --> C["R·L optimised"]
  end
  subgraph Conformational selection
    D["R (open) ⇌ R* (closed, rare)"] --> E["R* + L → R*·L"]
  end
```

This matters computationally: a single static crystal structure may not show the
conformation a given ligand prefers. Flexible-receptor docking, ensemble docking
and molecular dynamics all try to capture protein motion. It also explains why
**cryptic pockets** — invisible in the apo structure — can open transiently and
be drugged.

**Next:** how affinity is measured in the lab.
