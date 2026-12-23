# What VLSI is and the CMOS inverter

**VLSI** (Very-Large-Scale Integration) is the art of putting *billions* of
transistors on a single chip. A modern CPU, GPU, or phone SoC is VLSI: the same
physics you will learn here, repeated a few billion times. The building block of
almost all of it is the **MOSFET used as a switch**, wired up in **CMOS**
(Complementary MOS).

## MOSFETs as switches

A MOSFET has a gate, a source, and a drain. The gate voltage decides whether the
drain-source path conducts:

- **NMOS** - turns **on** when the gate is **high**, passes a strong 0. Think of
  it as a switch to ground.
- **PMOS** - turns **on** when the gate is **low**, passes a strong 1. Think of
  it as a switch to the supply $V_{DD}$.

The two are complementary, which is the whole trick of CMOS.

## The static CMOS inverter

Stack one PMOS (top, to $V_{DD}$) and one NMOS (bottom, to ground), gates tied
together as the input, drains tied together as the output:

```mermaid
flowchart TB
  VDD["VDD"] --> P["PMOS (on when in = 0)"]
  P --> OUT(("out"))
  OUT --> N["NMOS (on when in = 1)"]
  N --> GND["ground"]
  IN["in"] --> P
  IN --> N
```

- Input **0** -> PMOS on, NMOS off -> output pulled to **1**.
- Input **1** -> PMOS off, NMOS on -> output pulled to **0**.

Exactly **one** network conducts at a time, so in the steady state there is no
direct path from $V_{DD}$ to ground: a static CMOS gate draws **almost no static
current**. That single property is why CMOS won and why your laptop battery
lasts hours instead of minutes.

## The voltage transfer characteristic (VTC)

Sweep the input from 0 to $V_{DD}$ and plot the output. The result is the
**VTC**: flat-high, a sharp drop near the switching threshold $V_M$, then
flat-low. The steep middle is the **gain** region. Slide $V_{DD}$ and watch the
curve rescale:

```plot
{"title": "CMOS inverter VTC (idealized, slide VDD)", "xLabel": "input Vin (V)", "yLabel": "output Vout (V)", "xRange": [0, 3.3], "yRange": [0, 3.3], "grid": true, "controls": [{"name": "VDD", "range": [1, 3.3], "value": 3.3, "label": "supply VDD (V)"}], "functions": [{"expr": "VDD/(1 + exp(12*(x - VDD/2)/VDD))", "label": "Vout(Vin)"}]}
```

## Noise margins

A gate must reject small voltage disturbances. The **noise margins** measure
how much noise an input can tolerate and still be read correctly:

$$NM_H = V_{OH} - V_{IH}, \qquad NM_L = V_{IL} - V_{OL}.$$

We unpack these in the lab at the end of this course.

## Same idea, two languages

```systemverilog
// Behavioral RTL: synthesis maps this to a CMOS inverter.
module inv (input  logic a,
            output logic y);
  assign y = ~a;
endmodule
```

```python
def cmos_inverter(a: int) -> int:
    return 0 if a else 1  # ideal: in=1 -> out=0, in=0 -> out=1
```

**Next:** building real combinational logic from pull-up/pull-down networks.
