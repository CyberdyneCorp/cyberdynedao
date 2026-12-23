
# Linear impulse and momentum

Integrating Newton's law over *time* gives the **impulse-momentum** principle:
$$\int_{t_1}^{t_2}\sum\mathbf F\,dt = m\mathbf v_2 - m\mathbf v_1.$$
The left side is the linear impulse; the right is the change in linear momentum $\mathbf p=m\mathbf v$. This is the tool of choice for short, hard-to-model forces (impacts, thrust) where you know the impulse but not the instantaneous force.

If the net external impulse is zero, momentum is **conserved** — the cornerstone of collision and recoil analysis. For two particles with no external force, $m_A\mathbf v_A+m_B\mathbf v_B$ is constant before and after interaction.

Example: a $0.15\,$kg ball hits a wall at $20\,$m/s and rebounds at $15\,$m/s. Impulse $=m(v_2-v_1)=0.15(15-(-20))=5.25\,$N·s; over a $5\,$ms contact the average force is $\approx 1050\,$N.

```plot
{"title": "Impulse delivered vs contact time (fixed dp)", "xLabel": "contact time (ms)", "yLabel": "avg force (N)", "xRange": [1,20], "yRange": [0,6000], "grid": true, "functions": [{"expr": "5250/x", "label": "F_avg = dp / dt", "color": "#2563eb"}]}
```

```python
m, v1, v2 = 0.15, -20.0, 15.0     # toward wall negative
J = m*(v2 - v1)                   # impulse, N*s
F_avg = J/0.005                   # 5 ms contact
print(f"impulse {J:.2f} N*s, avg force {F_avg:.0f} N")
```

**Next:** angular momentum and impact.
