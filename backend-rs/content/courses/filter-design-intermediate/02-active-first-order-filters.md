\
# Active first-order filters

Take the inverting amplifier and make one impedance frequency-dependent.

**Active low-pass:** put a capacitor $C_f$ across the feedback resistor $R_f$. The
feedback impedance falls at high frequency, so gain rolls off:

$$H(s) = -\frac{R_f}{R_{in}}\cdot\frac{1}{1 + s R_f C_f}, \qquad
\omega_c = \frac{1}{R_f C_f}.$$

You now get **passband gain and filtering at once** — something a passive RC
cannot do. **Active high-pass:** instead put a capacitor in series with the input
resistor. The magnitude of the active low-pass (with passband gain $K = 2$):

```plot
{"title": "Active first-order low-pass with gain K = 2", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 6], "yRange": [0, 2.2], "functions": [{"expr": "2/sqrt(1+x^2)", "label": "|H| = K/√(1+(ω/ωc)²)", "color": "#2563eb"}], "points": [{"x": 1, "y": 1.414, "label": "−3 dB from K", "color": "#dc2626", "size": 6}]}
```

The active low-pass stage:

```mermaid
flowchart LR
    VIN([Vin]) --> RIN[Rin] --> M((− / virtual gnd))
    M --> OP[op-amp] --> VOUT([Vout])
    M -. Rf .-> VOUT
    M -. Cf .-> VOUT
    P((+)) --> GND([ground])
    P --> OP
```

Still only $-20\,$dB/decade — but buffered, with gain, and ready to cascade. For
a steeper edge we need second-order stages.

**Next:** the Sallen-Key topology.
