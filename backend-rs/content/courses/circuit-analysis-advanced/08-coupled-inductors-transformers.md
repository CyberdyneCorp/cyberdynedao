\
# Coupled inductors & transformers

When two inductors share magnetic flux, current in one induces voltage in the
other — they are **magnetically coupled**. The coupled equations are:

$$v_1 = L_1\frac{di_1}{dt} + M\frac{di_2}{dt}, \qquad
v_2 = M\frac{di_1}{dt} + L_2\frac{di_2}{dt},$$

where $M$ is the **mutual inductance**. The **coupling coefficient**

$$k = \frac{M}{\sqrt{L_1 L_2}}, \qquad 0 \le k \le 1$$

measures how much flux is shared ($k \to 1$ is tight coupling). **Dot
convention** marks the winding ends with matching flux polarity and fixes the
sign of $M$.

An **ideal transformer** ($k = 1$, no losses) scales voltage and current by the
**turns ratio** $n = N_1/N_2$:

$$\frac{V_1}{V_2} = n, \qquad \frac{I_1}{I_2} = \frac{1}{n},$$

so power in equals power out. A key consequence is **impedance reflection**: a
load $Z_L$ on the secondary appears from the primary as

$$Z_\text{in} = n^2 Z_L.$$

Step the turns ratio and watch a fixed $8\,\Omega$ secondary load reflect to the
primary as $n^2 \times 8$:

```plot
{"title": "Reflected impedance Z_in = n²·Z_L (Z_L = 8 Ω)", "xLabel": "turns ratio n = N1/N2", "yLabel": "Z_in (Ω)", "xRange": [0.5, 5], "yRange": [0, 100], "functions": [{"expr": "x^2*8", "label": "Z_in = n²·8", "color": "#2563eb"}], "points": [{"x": 2, "y": 32, "label": "n = 2 → 32 Ω", "color": "#dc2626", "size": 7}]}
```

This is how transformers match a loudspeaker to an amplifier, step grid voltages
up and down, and isolate circuits.

**Next:** put the whole toolkit to work.
