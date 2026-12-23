# Generation of high voltages

Test labs make three kinds of high voltage, each with its own circuit.

**High AC** — a single test transformer is limited by insulation and size, so
high test voltages use a **cascade** of transformers, each stacked on the
insulated tank of the one below so their secondary voltages add:

$$V_{\text{total}} = V_1 + V_2 + V_3 + \dots$$

**High DC** — rectify AC and pump it up with a **Cockcroft–Walton voltage
multiplier**: a ladder of diodes and capacitors that, in $n$ stages from a peak
$V_m$, ideally reaches

$$V_{\text{DC}} \approx 2 n V_m,$$

with ripple and voltage drop that grow with load and stage count.

**Impulse** — to mimic lightning, a bank of capacitors is **charged in parallel**
to a DC voltage, then **discharged in series** through spark gaps (a **Marx
generator**), multiplying the output and shaping it with resistors into a fast
surge.

```mermaid
flowchart LR
  DC["DC charging supply"] --> C1["cap stage 1"]
  C1 -. "spark gap" .-> C2["cap stage 2"]
  C2 -. "spark gap" .-> C3["cap stage 3"]
  C3 --> RS["wave-shaping R"] --> OUT["impulse output"]
```

Each generator pairs with a way to **measure** what it produced — next.

**Next:** measuring voltages too high to put on a meter.
