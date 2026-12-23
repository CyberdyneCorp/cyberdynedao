# Components, symbols & schematics

A **schematic** is the electrical blueprint of a circuit: it says *what connects
to what*, with zero regard for physical position. Everything that follows -
layout, manufacturing, debugging - traces back to it.

## The vocabulary

| Term | Meaning |
|------|---------|
| **Symbol** | the drawn shape of a part (resistor zig-zag, op-amp triangle) |
| **Reference designator** | the part's label: R1, C3, U2, J4, Q1 |
| **Pin** | a single electrical connection point on a part |
| **Net** | a set of pins that are electrically the same node (a wire) |
| **Net label** | a name (GND, +3V3, SDA) that ties pins together without a drawn line |
| **BOM** | bill of materials - every part, its value, package and part number |

Reference designators follow a convention: **R** resistor, **C** capacitor, **L**
inductor, **D** diode, **Q** transistor, **U** integrated circuit, **J**
connector, **Y** crystal, **SW** switch. A real board's debugging starts by
finding "R47" on the schematic and on the board.

## A net is just a node

A **net** in EDA is exactly a **node** from circuit analysis: every pin on the
same net is the same voltage. You connect pins either by drawing a wire or by
giving them the **same net label** - on a dense schematic, labels keep it
readable.

```mermaid
flowchart LR
  VIN["+3V3 (net)"] --> R1["R1 1k"] --> N(("SENSE (net)"))
  N --> R2["R2 2k"] --> GND["GND (net)"]
  N --> U1["U1 pin 3 (ADC)"]
```

Above, three pins share the **SENSE** net; R1 and R2 form a divider whose midpoint
the ADC reads. The same divider math from any electronics course applies:

$$V_{SENSE} = V_{in}\,\frac{R_2}{R_1 + R_2}.$$

Slide $R_1$ and watch where a 3.3 V rail lands on the ADC input as $R_2$ grows:

```plot
{"title": "Sense divider: Vsense = 3.3 * R2/(R1+R2) (slide R1)", "xLabel": "R2 (kohm)", "yLabel": "Vsense (V)", "xRange": [0, 50], "yRange": [0, 3.3], "grid": true, "controls": [{"name": "R1", "range": [1, 50], "value": 10, "label": "R1 (kohm)"}], "functions": [{"expr": "3.3*x/(R1+x)", "label": "Vsense"}]}
```

## The BOM is half the design

Two boards with identical schematics but different part numbers can behave
completely differently (a 16 V vs 6.3 V cap, a 1% vs 5% resistor). The BOM is the
contract with the factory: reference designator, value, package/footprint,
manufacturer part number, and quantity.

```matlab
% A divider's mid-voltage from its two resistors
Vin = 3.3; R1 = 10e3; R2 = 20e3;
Vsense = Vin * R2/(R1+R2);     % 2.2 V
```

```python
Vin, R1, R2 = 3.3, 10e3, 20e3
Vsense = Vin * R2/(R1+R2)      # 2.2 V
```

> **Practical insight:** name your nets meaningfully (+5V, USB_DP, MOTOR_A) - a
> well-labelled schematic is self-documenting, and the net names carry through to
> the layout where you debug.

**Next:** turning that schematic into copper - footprints, layers and the flow.
