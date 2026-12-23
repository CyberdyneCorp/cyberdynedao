# Transistors: BJT & MOSFET

The **transistor** is the invention that built the modern world: a small signal
controls a large one. It does two jobs - **amplify** and **switch** - and comes
in two great families.

## BJT (bipolar junction transistor)

**Current-controlled**: a small base current $I_B$ controls a large collector
current $I_C = \beta I_B$ (with $\beta$ ~ 100). Three regions:

- **Cut-off** - off (no base current).
- **Active** - amplifier ($I_C = \beta I_B$, roughly constant).
- **Saturation** - fully on, a closed switch.

## MOSFET (the one in every chip)

**Voltage-controlled**: the gate voltage $V_{GS}$ (no steady gate current)
controls the drain current. Above the **threshold** $V_{th}$ it turns on. Its
near-zero static gate current and easy scaling are why **CMOS** (complementary
n- and p-MOSFETs) makes up essentially all digital logic and most modern analog.

| | BJT | MOSFET |
|--|-----|--------|
| Controlled by | base **current** | gate **voltage** |
| On-state | $V_{CE,sat}$ ~ 0.2 V | $R_{DS(on)}$ (a small resistance) |
| Best at | analog gain, fast switching | digital, power switching, integration |

```mermaid
flowchart LR
  IN["small input (Ib or Vgs)"] --> T["transistor"]
  SUP["supply"] --> T
  T --> OUT["large controlled output (Ic or Id)"]
```

## As a switch vs. as an amplifier

Drive it hard between cut-off and saturation and it's a **switch** (logic, motor
drivers, power supplies). Bias it in the **active/saturation-region** middle and
small input wiggles become large output wiggles - an **amplifier**. Biasing
(setting that operating point with resistor networks) is the heart of analog
design.

```matlab
beta = 100; Ib = 20e-6;
Ic = beta * Ib;                   % 2 mA in the active region
```

```python
beta, Ib = 100, 20e-6
Ic = beta * Ib                    # 2 mA
```

> **Practical insight:** for switching, drive a BJT base hard (into saturation)
> or a MOSFET gate fully above threshold - a half-on transistor dissipates huge
> power. For amplifiers, a stable bias point that resists temperature drift is
> everything.

**Next:** setting the operating point - biasing in linear and switching modes.
