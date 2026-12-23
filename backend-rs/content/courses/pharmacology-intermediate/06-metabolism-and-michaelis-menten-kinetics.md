
# Metabolism and Michaelis-Menten kinetics

Most drugs are eliminated after **biotransformation** by enzymes — chiefly the
hepatic **cytochrome P450** family (CYP3A4, CYP2D6, CYP2C9 and others). Because
enzymes are saturable, metabolic rate obeys **Michaelis-Menten kinetics**:

$$v = \frac{V_{max}[S]}{K_m + [S]}$$

Here $V_{max}$ is the maximal rate and $K_m$ the substrate concentration at half
$V_{max}$. At low concentrations ($[S] \ll K_m$) rate is roughly proportional to
$[S]$ — this is the **first-order** regime that gives the constant half-life of
ordinary PK. As $[S]$ rises toward and beyond $K_m$, the enzyme saturates and
elimination becomes **zero-order** (constant amount per unit time).

This **capacity-limited** behaviour is clinically dangerous: for drugs like
**phenytoin, ethanol and high-dose aspirin**, a small dose increase near
saturation causes a disproportionate jump in concentration. Inhibition (e.g.
grapefruit juice on CYP3A4) and induction (rifampicin, phenobarbital) of these
enzymes are major sources of **drug-drug interactions**.

```plot
{"title": "Michaelis-Menten metabolic rate vs drug concentration", "xLabel": "drug concentration [S]", "yLabel": "rate of metabolism v", "xRange": [0,20], "yRange": [0,10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v (Vmax=8, Km=2)", "color": "#16a34a"}]}
```

**Next:** dosing regimens and steady state.
