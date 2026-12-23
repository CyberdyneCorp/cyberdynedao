\
# Op-amp basics for filters

Active filters replace lossy inductors with **op-amps**, capacitors and
resistors. Start from the **ideal op-amp**:

- Infinite open-loop gain, infinite input impedance, zero output impedance.
- With negative feedback, the two **golden rules** hold: no current flows into
  the inputs, and the inputs sit at the **same voltage** ("virtual short").

Two building blocks recur everywhere:

- **Inverting amplifier:** $V_{out} = -\dfrac{R_f}{R_{in}}V_{in}$. The "−" input
  is a **virtual ground**, which makes node equations easy.
- **Non-inverting amplifier:** $V_{out} = \left(1 + \dfrac{R_f}{R_g}\right)V_{in}$,
  with very high input impedance.

The non-inverting stage's gain vs the feedback ratio $R_f/R_g$:

```plot
{"title": "Non-inverting gain = 1 + Rf/Rg", "xLabel": "Rf/Rg", "yLabel": "gain", "xRange": [0, 10], "yRange": [0, 12], "functions": [{"expr": "1 + x", "label": "1 + Rf/Rg", "color": "#2563eb"}]}
```

The inverting and non-inverting stages side by side:

```mermaid
flowchart LR
    subgraph Inverting
      VINA([Vin]) --> RIN[Rin] --> M((−))
      M --> OPA[op-amp] --> VOA([Vout])
      OPA -. Rf .-> M
      P((+)) --> GNDA([ground])
      P --> OPA
    end
    subgraph NonInverting
      VINB([Vin]) --> PP((+)) --> OPB[op-amp] --> VOB([Vout])
      OPB -. Rf .-> MM((−))
      MM -. Rg .-> GNDB([ground])
    end
```

Because the op-amp **buffers** the output, you can cascade stages without each
one loading the last — the key advantage over passive filters.

**Next:** the first active filters.
