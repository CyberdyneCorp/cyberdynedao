# Power in CMOS: dynamic, short-circuit & leakage

A static CMOS gate draws little *static* current - but a billion of them
switching fast still burns watts. Total power has three parts:

$$P = \underbrace{\alpha C V_{DD}^2 f}_{\text{dynamic}} + \underbrace{P_{sc}}_{\text{short-circuit}} + \underbrace{V_{DD} I_{leak}}_{\text{leakage (static)}}.$$

## 1. Dynamic (switching) power

Every time an output charges its load to $V_{DD}$ and back, it dissipates
$C V_{DD}^2$ of energy. With activity factor $\alpha$ (fraction of cycles a node
switches) at frequency $f$:

$$P_{dyn} = \alpha\,C\,V_{DD}^2\,f.$$

The **$V_{DD}^2$** dependence is the single most important lever in low-power
design: halving the voltage quarters the dynamic power. Slide $V_{DD}$:

```plot
{"title": "Dynamic power vs supply voltage (P = a C VDD^2 f, slide activity)", "xLabel": "supply voltage VDD (V)", "yLabel": "dynamic power (relative)", "xRange": [0.5, 1.5], "yRange": [0, 12], "grid": true, "controls": [{"name": "alpha", "range": [0.1, 1], "value": 0.5, "label": "activity factor"}], "functions": [{"expr": "alpha*5*x*x", "label": "P_dyn"}]}
```

## 2. Short-circuit power

During an input transition, both the PUN and PDN are briefly on at once, so a
small current flows straight through. Fast (sharp) input edges minimize it;
typically a few percent of total power.

## 3. Leakage (static) power

Even when "off," a MOSFET leaks **subthreshold** current that rises
*exponentially* as the threshold $V_{th}$ drops. Modern nodes leak a lot, and
leakage **dominates** when a chip is idle. It also rises steeply with
temperature. Slide $V_{th}$ and watch leakage explode at low thresholds:

```plot
{"title": "Subthreshold leakage vs threshold voltage (slide temperature)", "xLabel": "threshold Vth (V)", "yLabel": "leakage current (relative)", "xRange": [0.1, 0.6], "yRange": [0, 12], "grid": true, "controls": [{"name": "Tfac", "range": [0.5, 2], "value": 1, "label": "temperature factor"}], "functions": [{"expr": "10*exp(-(x - 0.1)/(0.08*Tfac))", "label": "I_leak"}]}
```

## Power gating

The fix for idle leakage is **power gating**: insert a big "sleep" transistor
that disconnects a block from the supply when it is not in use, cutting its
leakage to nearly zero. It is a cornerstone of phone-chip battery life.

```systemverilog
// A clock-enable cuts dynamic power on an idle register (clock gating idea).
module gated_reg (input logic clk, en, input logic [7:0] d,
                  output logic [7:0] q);
  always_ff @(posedge clk)
    if (en) q <= d;     // synthesis can map to a clock-gated register
endmodule
```

```python
def dynamic_power(alpha: float, C: float, vdd: float, f: float) -> float:
    return alpha * C * vdd**2 * f  # the VDD^2 lever dominates
```

> **Practical insight:** dynamic power says "lower the voltage and clock only
> what you need"; leakage says "raise the threshold or power-gate idle blocks."
> Modern design juggles both with multi-Vt cells and power domains (Advanced).

**Next:** the wires that connect it all - interconnect delay.
