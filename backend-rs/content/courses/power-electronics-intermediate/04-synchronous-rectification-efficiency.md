# Synchronous rectification & efficiency

The freewheeling **diode** in a basic buck drops ~0.5-0.7 V whenever it
conducts - at 10 A that's 5-7 W wasted, often the biggest loss in a low-voltage
converter. **Synchronous rectification** replaces it with a second MOSFET (the
"low-side" switch) driven on when the diode would conduct, dropping only
$I \cdot R_{DS(on)}$ - a few tens of millivolts. This is standard in any
efficient modern buck.

## The loss budget

Total loss is the sum of:

- **Conduction** - $I^2 R_{DS(on)}$ in the switches, $I^2 \cdot DCR$ in the
  inductor. Dominates at **high load**.
- **Switching** - overlap loss + gate-charge loss, $\propto f_{sw}$. Dominates at
  **light/medium load**.
- **Quiescent** - controller bias, always present. Dominates at **very light
  load**.

So efficiency is low at light load (fixed losses dominate a tiny output), peaks
in the middle, and droops at high load ($I^2$ conduction loss):

```plot
{"title": "Converter efficiency vs load current (typical synchronous buck)", "xLabel": "load current (A)", "yLabel": "efficiency", "xRange": [0.1, 8], "yRange": [0, 1.0], "grid": true, "functions": [{"expr": "0.97*(1 - exp(-3*x)) - 0.004*x^2", "label": "efficiency"}]}
```

## Dead time and shoot-through

The high- and low-side MOSFETs must **never be on together** (that shorts the
input - "shoot-through", instant destruction). The gate driver inserts a small
**dead time** between turning one off and the other on - a tiny gap where the
body diode conducts.

```matlab
Iload=10; Rdson=5e-3;
Pdiode = 0.6*Iload;            % 6 W with a diode
Psync  = Iload^2*Rdson;        % 0.5 W with a sync MOSFET
```

```python
Iload, Rdson = 10, 5e-3
Pdiode = 0.6*Iload             # 6 W with a diode
Psync = Iload**2*Rdson         # 0.5 W with a sync MOSFET
```

> **Practical insight:** to lift light-load efficiency, controllers drop into
> **pulse-skipping / PFM** modes (lower effective $f_{sw}$); to lift heavy-load
> efficiency, parallel MOSFETs and minimise $R_{DS(on)}$ and inductor DCR. Always
> respect dead time.

**Next:** controlling power from the AC line - thyristors.
