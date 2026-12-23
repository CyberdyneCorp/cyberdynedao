# The VNA & S-parameter measurement

The **Vector Network Analyzer (VNA)** is the premier instrument for characterising
high-frequency components and channels — filters, antennas, cables, amplifiers,
PCB interconnects (you met S-parameters in the Signal Integrity track; here's how
they're *measured*). "**Vector**" means it measures both **magnitude and phase** of
the reflected and transmitted waves — full complex S-parameters.

**What it does:** the VNA sends a known **stimulus** (a swept sine) into a port and
measures the **incident, reflected, and transmitted** waves at each port, computing
the **S-parameters** (S11 reflection/return loss, S21 transmission/insertion loss,
etc.) vs frequency. From S-parameters you derive impedance, match, gain, group
delay, and more.

**Why calibration is everything for a VNA:** at GHz frequencies, the **cables,
connectors, and test fixtures** between the VNA and your device have their own loss,
delay, and reflections that **dwarf** the tiny effects you're trying to measure.
Raw VNA data is meaningless until you mathematically **remove** those systematic
errors by measuring **known standards** — moving the **measurement reference plane**
right up to your device.

**SOLT calibration** — the classic method — measures four known standards at the
cable ends:

```
Short, Open, Load (50 Ω), Thru
```

From these the VNA solves for its systematic **error terms** (directivity, source/
load match, tracking) and corrects every subsequent measurement. Other methods —
**TRL** (Thru-Reflect-Line, for fixtures/on-wafer), **electronic cal (ECal)** —
trade convenience for accuracy.

**Error correction** is the heart of it: a calibrated VNA can resolve return losses
of −40 dB or better because the cal **subtracts** the fixture's own reflections.
Skip or botch the cal and you measure your cables, not your device.

The professional reality: a VNA measurement is only as good as its **calibration and
reference-plane definition**. Mastering "measure the standards, set the reference
plane at the DUT, then trust the corrected data" is the core VNA skill — and a
direct application of the reflection/transmission physics from the SI track. This
makes calibration itself the next, broader topic.
