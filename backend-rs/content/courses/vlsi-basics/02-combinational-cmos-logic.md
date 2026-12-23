# Combinational CMOS logic

An inverter is one transistor each side. Real gates use a **pull-up network**
(PUN, PMOS to $V_{DD}$) and a **pull-down network** (PDN, NMOS to ground) that
are **logical complements** of each other:

- The PDN pulls the output **low** for exactly the input combinations where the
  function is 0.
- The PUN pulls the output **high** for the complementary combinations.

Series NMOS = AND in the pull-down; parallel NMOS = OR. The PUN is the dual:
series becomes parallel.

## NAND and NOR

A 2-input **NAND** has two NMOS in **series** (output low only when *both* inputs
are high) and two PMOS in **parallel**:

```mermaid
flowchart TB
  VDD["VDD"] --> PA["PMOS a"] --> OUT(("out"))
  VDD --> PB["PMOS b"] --> OUT
  OUT --> NA["NMOS a (series)"]
  NA --> NB["NMOS b (series)"]
  NB --> GND["ground"]
```

A 2-input **NOR** is the mirror image: NMOS in parallel, PMOS in series. In CMOS,
**NAND and NOR are the natural gates** - AND/OR cost an extra inverter. Static
CMOS gates are always **inverting**, so designers build logic from NAND/NOR/INV.

## Transistor sizing

Electrons (NMOS) are roughly 2-3x more mobile than holes (PMOS), so a PMOS must
be made **wider** to source as much current as an NMOS sinks. To get a symmetric
inverter you size $W_p/W_n \approx 2$. In a NAND, the **series** NMOS each see
half the drive, so they are widened; in a NOR the **series** PMOS hurt more,
which is why NOR is usually slower than NAND. The drive current rises with the
width-to-length ratio:

$$I_D \propto \frac{W}{L}\,(V_{GS} - V_{th})^2 \;\text{(saturation, long channel)}.$$

Slide the threshold and watch the saturation drive current of one transistor:

```plot
{"title": "MOSFET saturation drive vs gate voltage (slide threshold)", "xLabel": "gate voltage Vgs (V)", "yLabel": "drain current Id (relative)", "xRange": [0, 3.3], "yRange": [0, 12], "grid": true, "controls": [{"name": "Vth", "range": [0.3, 1.2], "value": 0.6, "label": "threshold Vth (V)"}], "functions": [{"expr": "(x > Vth)*1.5*(x - Vth)^2", "label": "Id (on above Vth)"}]}
```

## Two languages, one NAND

```systemverilog
module nand2 (input  logic a, b,
              output logic y);
  assign y = ~(a & b);   // synthesizes to series-NMOS / parallel-PMOS
endmodule
```

```python
def nand2(a: int, b: int) -> int:
    return 0 if (a and b) else 1
```

> **Practical insight:** every standard-cell library is a catalog of pre-sized,
> pre-laid-out gates (INV, NAND, NOR, AOI, flip-flops) at several drive
> strengths (1x, 2x, 4x). Synthesis picks from this catalog - you rarely draw
> transistors by hand.

**Next:** adding memory - sequential CMOS.
