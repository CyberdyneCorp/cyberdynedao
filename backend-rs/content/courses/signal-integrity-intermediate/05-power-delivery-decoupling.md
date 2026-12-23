# Power delivery & decoupling

Signals are only as clean as the **power** behind them. Every time a gate
switches, it pulls a sharp **current transient** from the supply. The **Power
Delivery Network (PDN)** — the regulators, planes, vias, and capacitors feeding the
chips — must supply that current **without the voltage sagging or ringing**, across
a huge frequency range. Poor power integrity shows up as supply noise that
modulates signals, creates jitter, and radiates.

The core relationship is **Ohm's law for the PDN**: a current transient ΔI across
the PDN impedance Z produces a voltage ripple `ΔV = ΔI × Z`. To keep ripple under
budget (say 5% of VDD) while ΔI can be amperes in nanoseconds, the PDN must present
a **low impedance** over frequency:

$$ Z_{\text{target}} = \frac{\Delta V_{\text{allowed}}}{\Delta I_{\text{max}}} $$

No single component is low-impedance everywhere, so the PDN is a **team of sources**
covering different frequency bands:

```
DC–kHz:   the voltage regulator (VRM)
kHz–MHz:  bulk capacitors (large electrolytic/tantalum)
MHz–100s MHz: ceramic decoupling caps (many small 0.1µF/0.01µF near pins)
GHz:      the power/ground plane capacitance & on-die capacitance
```

Key practices for power integrity:

- **Decoupling capacitors** placed **close** to each power pin act as **local
  charge reservoirs**, supplying the fast transient before the distant regulator
  can react. Placement and the **mounting inductance** (via/pad loops) matter as
  much as the capacitance — a perfectly-valued cap with a long, inductive
  connection is useless at high frequency.
- **Solid power/ground planes** provide low-inductance distribution and
  high-frequency plane capacitance.
- **Avoid plane splits** under high-speed signals — a signal's **return current**
  flows in the reference plane right beneath it; a gap forces a detour that adds
  inductance, noise, and EMI (a major, often-missed SI/PI/EMC issue).

The unifying idea — **return current**: every signal current loops back through the
nearest plane, so **signal integrity and power integrity are inseparable**. A clean
PDN and continuous reference planes are prerequisites for clean signals, which is
why PI is a core part of high-speed design, not a separate afterthought.
