# What is signal integrity?

In a slow circuit a wire is just a wire — connect A to B and the voltage at B
equals the voltage at A. **Signal integrity (SI)** is the engineering of keeping
that true when signals get **fast**: at high edge rates, a copper trace stops
behaving like an ideal wire and starts behaving like a **transmission line**, and
the clean square wave you sent can arrive ringing, rounded, or corrupted.

**The key question: lumped or distributed?** A wire can be treated as a simple
**lumped** node (one voltage everywhere) only if a signal crosses it almost
instantly compared to how fast the signal changes. Once the **propagation delay**
along the wire is a meaningful fraction of the signal's **rise time**, different
points on the wire are at different voltages *at the same instant* — it's
**distributed**, and transmission-line effects appear.

The practical rule of thumb: treat an interconnect as a transmission line when

```
length  >  (rise_time × propagation_speed) / 6     (roughly)
```

— equivalently, when the line's one-way delay exceeds ~⅙ of the signal's rise
time. Note what matters is **rise time, not clock frequency**: a 10 MHz clock with
100 ps edges has the same SI problems as a multi-GHz signal, because SI is driven
by **how fast the edge changes**, not how often.

Why this matters more every year: edge rates keep getting faster (DDR, PCIe, USB,
HDMI, SerDes all run at multi-Gbps), so traces that were "just wires" a generation
ago now ring, reflect, and crosstalk. The symptoms SI fights:

- **Reflections / ringing** from impedance mismatches (this course).
- **Crosstalk** between neighbouring traces (next course).
- **Attenuation & jitter** that close the **eye** (next course).
- **Power-supply noise** through the delivery network.

SI is where **digital design meets electromagnetics**: the logic is 1s and 0s, but
whether those 1s and 0s arrive intact is an analog, high-frequency problem. This
track teaches you to keep fast edges clean — starting with the transmission line.
