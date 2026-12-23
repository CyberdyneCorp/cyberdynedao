
# Entropy and isentropic processes

The second law gets a property: **entropy** $S$, defined via the reversible heat
transfer

$$dS = \left(\frac{\delta Q}{T}\right)_{rev} \qquad \Delta S = \int \frac{\delta Q_{rev}}{T}$$

The **Clausius inequality** $\oint \delta Q/T \le 0$ gives the **entropy balance**
for a control volume:

$$\Delta S_{gen} = \Delta S_{sys} - \sum \frac{Q_k}{T_k} \ge 0$$

Entropy generation $S_{gen} \ge 0$ measures irreversibility; it is zero only for a
reversible process. A **reversible adiabatic** process therefore has $S_{gen}=0$
and $Q=0$, i.e. constant entropy - **isentropic**. For an ideal gas with constant
specific heats:

$$\frac{T_2}{T_1} = \left(\frac{p_2}{p_1}\right)^{(\gamma-1)/\gamma} = \left(\frac{v_1}{v_2}\right)^{\gamma-1}$$

On a **T-s diagram**, area under a reversible path is heat. An ideal-gas isobar
$T = T_1 \exp(s/c_p)$ rises exponentially in $s$:

```plot
{"title": "Ideal-gas isobar on T-s: T = T1*exp(s/cp)", "xLabel": "entropy change s - s1 (kJ/kg.K)", "yLabel": "temperature T (K)", "xRange": [0, 1.5], "yRange": [300, 1400], "grid": true, "functions": [{"expr": "300*exp(x/1.005)", "label": "p = const", "color": "#2563eb"}]}
```

Component efficiency uses the isentropic case as the yardstick - e.g. turbine
$\eta_T = (h_1 - h_2)/(h_1 - h_{2s})$.

```python
# Isentropic outlet temperature, air, gamma=1.4
gamma = 1.4
T1, p1, p2 = 300.0, 100.0, 800.0   # K, kPa
T2s = T1 * (p2/p1)**((gamma-1)/gamma)
print(f"T2s = {T2s:.1f} K")
```

**Next:** assemble these tools into a real power plant - the Rankine cycle.
