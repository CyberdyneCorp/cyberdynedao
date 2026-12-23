# Design example: an RX front-end from spec to budget

Time to design top-down. Suppose a $2.4\,\text{GHz}$ receiver must hit:
**sensitivity $-95\,\text{dBm}$** in a $10\,\text{MHz}$ channel needing
**SNR $= 10\,\text{dB}$**, with a strong nearby interferer demanding
**input IP3 $\ge -10\,\text{dBm}$**.

**Step 1 — noise budget.** Thermal floor is $-174\,\text{dBm/Hz}$; in
$10\,\text{MHz}$ ($+70\,\text{dB}$) the noise is $-104\,\text{dBm}$. With the SNR
requirement, the allowed **system noise figure** is

$$NF_{\text{sys}} = \underbrace{-95}_{\text{sens}} - \underbrace{(-104)}_{\text{floor}} - \underbrace{10}_{\text{SNR}} = -1?\;\Rightarrow\;NF_{\text{sys}} \le 9\,\text{dB}.$$

(Sensitivity $=$ floor $+ NF + $ SNR, so $NF \le -95 - (-104) - 10 + 10 = 9\,\text{dB}$ — comfortable; budget the chain to $\sim 4\,\text{dB}$ for margin.)

**Step 2 — allocate blocks (Friis & inverse-IP3).** Front-end gain suppresses
later noise but *worsens* linearity. A first cut:

```mermaid
flowchart LR
  ANT["antenna"] --> LNA["LNA: G=15 dB, NF=1.5 dB, IIP3=0 dBm"]
  LNA --> MIX["mixer: G=8 dB, NF=10 dB, IIP3=+5 dBm"]
  MIX --> FILT["IF/BB filter: loss 2 dB"]
  FILT --> VGA["VGA + ADC driver: NF=15 dB, IIP3=+15 dBm"]
```

Apply **Friis**: $F_2$ is divided by the LNA gain ($\times 31.6$), so the mixer's
$10\,\text{dB}$ $NF$ contributes little — total $NF \approx 2.5\text{–}3\,\text{dB}$. Apply
**inverse IP3** (input-referred): the *highest-gain-ahead* stage hurts linearity
most, so the LNA's IIP3 dominates and the cascade IIP3 lands near
$-7\,\text{dBm}$ — meeting the $-10\,\text{dBm}$ target with margin.

**Step 3 — the tension, visualised.** Increasing LNA gain *lowers* the NF curve
(better noise) but *lowers* the cascade IIP3 (worse linearity). The design point
is where both specs are met with margin — exactly where the two curves bracket
the target band.

```plot
{"title": "RX front-end: LNA gain trades noise figure vs linearity", "xLabel": "LNA gain (dB)", "yLabel": "level (dB / dBm)", "xRange": [6, 24], "yRange": [-14, 6], "functions": [{"expr": "5 - 0.12*x", "label": "cascade NF (dB) — falls", "color": "#2563eb"}, {"expr": "2 - 0.5*x + 0.008*x^2", "label": "cascade IIP3 (dBm) — falls", "color": "#dc2626"}], "points": [{"x": 15, "y": 3.2, "label": "NF spec met", "color": "#16a34a", "size": 6}, {"x": 15, "y": -7, "label": "IIP3 ≥ −10 dBm met", "color": "#16a34a", "size": 6}]}
```

**The takeaway:** RFIC design is **budgeting** — translate a system spec into a
noise/linearity/gain allocation per block, check it with Friis and inverse-IP3,
then design each block (LNA, mixer, LO, PA) to its slice. Every earlier lesson
plugs into one cell of this table.

**Next:** test what you've learned.
