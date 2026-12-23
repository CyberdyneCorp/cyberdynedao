# Power electronics: rectifiers, regulators & converters

Getting clean, stable DC from the wall (or a battery) is its own discipline.

## From AC to rough DC: rectifiers

A **bridge rectifier** (four diodes) flips the negative half of an AC sine up,
giving bumpy DC; a **reservoir capacitor** then smooths it, leaving some
**ripple**. Bigger cap (or higher frequency) = less ripple.

```mermaid
flowchart LR
  AC["AC mains"] --> RECT["bridge rectifier"] --> CAP["reservoir cap (smoothing)"] --> REG["regulator"] --> DC["clean DC"]
```

## From rough DC to clean DC: regulators

- **Linear regulator** (e.g. LDO): burns the excess voltage as heat. Simple,
  quiet, cheap - but inefficient when the drop is large
  ($\eta = V_{out}/V_{in}$).
- **Switching regulator** (SMPS): rapidly switches a transistor and uses an
  inductor + capacitor to transfer energy in packets. Efficiency often **90%+**,
  at the cost of switching noise.

## Switching converter topologies

| Converter | Does | $V_{out}$ |
|-----------|------|-----------|
| **Buck** | steps voltage **down** | $V_{out} = D\,V_{in}$ |
| **Boost** | steps voltage **up** | $V_{out} = V_{in}/(1-D)$ |
| **Buck-boost** | up or down (inverted) | $V_{out} = -V_{in}\,D/(1-D)$ |

The control knob is the **duty cycle** $D$ of the **PWM** (pulse-width
modulation) driving the switch - and a feedback loop (often a PID-like
compensator from the Control track) adjusts $D$ to hold $V_{out}$ steady.

```matlab
Vin = 12; D = 0.4;
Vout_buck  = D*Vin;               % 4.8 V
Vout_boost = Vin/(1-D);           % 20 V
```

```python
Vin, D = 12, 0.4
Vout_buck = D*Vin                 # 4.8 V
Vout_boost = Vin/(1-D)            # 20 V
```

> **Practical insight:** efficiency matters most in battery and high-power
> systems (switchers), low noise matters most near sensitive analog/RF (linear
> LDOs). Real designs often use a switcher to get close, then an LDO to clean up.

**Next:** rectify and smooth a supply in code.
