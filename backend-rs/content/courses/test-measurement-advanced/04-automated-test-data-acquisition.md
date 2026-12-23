# Automated test & data acquisition

Manual measurement doesn't scale: production test, long characterisation sweeps,
and repeatable validation demand **automation**. Modern test & measurement is as
much **software** as hardware — instruments are programmable nodes in a system.

**Controlling instruments — SCPI & interfaces:**

- **SCPI (Standard Commands for Programmable Instruments)** — a standardised ASCII
  command language most instruments speak: you send text like
  `MEAS:VOLT:DC?` and read back the value. Standardised commands mean code is
  largely **portable** across vendors.
- **Interfaces / buses** — historically **GPIB (IEEE-488)**; now **USB**, **LAN
  (LXI)**, and **PXI** (modular instruments in a chassis for high-density automated
  test). **VISA** is the common software API that abstracts the bus.
- **Drivers & frameworks** — **IVI** drivers, and ecosystems like **LabVIEW**,
  **Python (PyVISA)**, MATLAB — to script sweeps, sequence instruments, and log
  data.

**Data acquisition (DAQ):**

- **DAQ hardware** — multi-channel ADCs/DACs and digital I/O that turn a PC into a
  measurement system, sampling many sensors at once. Key specs echo the digitizing
  lesson: **resolution (bits), sample rate, channel count, simultaneous vs
  multiplexed** sampling.
- **Sensors → conditioning → digitize** — real DAQ needs **signal conditioning**
  (amplification, filtering — anti-alias filters!, isolation, bridge excitation for
  strain gauges, cold-junction comp for thermocouples) **before** the ADC.
- **Sampling discipline** — apply the Nyquist/anti-aliasing rules from the basics;
  timestamp and synchronise channels.

**Automated Test Equipment (ATE) & production test:**

- **ATE** runs a defined **test sequence** on each unit (power-up, stimulus,
  measure, compare to limits, pass/fail, log), often with a **fixture/bed-of-nails**
  or **boundary scan (JTAG)** to reach test points.
- Goals: **throughput**, **repeatability**, **traceable logging** (every unit's data
  stored), and **test coverage** (catching the defects that matter).

**Good automation practice:** check **instrument status/errors** after commands,
account for **settling time** (don't read before the measurement stabilises), handle
**ranges/overloads** programmatically, and **record metadata** (instrument IDs, cal
dates, settings) with every dataset for traceability.

The shift at the advanced level: a measurement is rarely a single reading — it's an
**automated system** that stimulates, measures, decides, and logs at scale, with the
**software** ensuring repeatability and traceability. Mastering SCPI/VISA + DAQ +
sound sampling/conditioning turns one-off lab measurements into reliable
characterisation and production test. You'll quantify a core automation payoff —
averaging to cut noise — next.
