\
# Kirchhoff's laws (KVL & KCL)

Ohm's law describes one element; **Kirchhoff's laws** connect the whole circuit.
They follow from conservation of energy and charge.

**Kirchhoff's Current Law (KCL).** The algebraic sum of currents entering any
**node** is zero — charge does not pile up:

$$\sum_{\text{into node}} i = 0.$$

**Kirchhoff's Voltage Law (KVL).** The algebraic sum of voltages around any
closed **loop** is zero — energy returns to where it started:

$$\sum_{\text{around loop}} v = 0.$$

Consider a source $V_s$ driving two resistors in a single loop. KVL around the
loop gives $V_s = v_1 + v_2 = i(R_1 + R_2)$, so the loop current is
$i = V_s/(R_1+R_2)$. KCL at every node here just says the same current flows
through the series elements:

```mermaid
flowchart LR
  A(("node A")) -->|"v1 = i R1"| B(("node B"))
  B -->|"v2 = i R2"| C(("node C / ground"))
  C -->|"Vs (source)"| A
```

These two laws plus Ohm's law are *complete*: any linear resistive circuit can
be solved with them. The systematic recipes (nodal and mesh analysis) are just
organised bookkeeping of KCL and KVL.

**Next:** the most common patterns — series, parallel and dividers.
