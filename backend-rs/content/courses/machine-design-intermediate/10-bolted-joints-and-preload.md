
# Bolted joints and preload

A bolted joint is designed by its **preload** $F_i$, not just the external load.
Tightening stretches the bolt (stiffness $k_b$) and squeezes the members
(stiffness $k_m$). They share an external load $P$ by the **joint stiffness
constant**:

$$C = \frac{k_b}{k_b+k_m}, \qquad
F_{\text{bolt}} = C\,P + F_i, \qquad
F_{\text{member}} = (1-C)\,P - F_i.$$

Because members are much stiffer than the slender bolt ($C \approx 0.2$-$0.3$),
most external load is carried by *relieving member compression* — the bolt sees
only a fraction of $P$, which is exactly why preload makes joints fatigue-proof.
Recommended preload is $F_i = 0.75\,F_p$ (reusable) or $0.90\,F_p$ (permanent),
where $F_p = A_t S_p$ is the proof load.

```python
At = 84.3e-6      # m^2 tensile stress area (M12)
Sp = 600e6        # Pa proof strength (grade 8.8)
Fp = At*Sp
Fi = 0.75*Fp
kb, km = 1.0, 4.0           # relative stiffnesses
C = kb/(kb+km)
P = 8e3                     # N external tensile load
F_bolt = C*P + Fi
print(f"proof load Fp = {Fp/1e3:.1f} kN, preload Fi = {Fi/1e3:.1f} kN")
print(f"C = {C:.2f}, bolt force = {F_bolt/1e3:.1f} kN")
```

```plot
{"title": "Bolt force vs external load (preloaded, C=0.2)", "xLabel": "external load P (kN)", "yLabel": "bolt force (kN)", "xRange": [0, 20], "yRange": [0, 45], "grid": true, "functions": [{"expr": "37.9 + 0.2*x", "label": "F_bolt = Fi + C P", "color": "#2563eb"}]}
```

Joint separation occurs when $P_0 = F_i/(1-C)$ — keep the working load well below
it.

**Next:** the Advanced course — springs, welds, reliability and optimization.
