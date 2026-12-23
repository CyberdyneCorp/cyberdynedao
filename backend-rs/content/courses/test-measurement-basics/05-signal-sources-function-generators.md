# Signal sources & function generators

Measurement is half the lab; the other half is **stimulus** — generating known
signals to drive a circuit so you can observe its response. The instruments:

- **Function generator** — produces standard waveforms (**sine, square, triangle,
  pulse, ramp**) with adjustable **frequency, amplitude, offset, and duty cycle**.
  The everyday source for testing.
- **Arbitrary Waveform Generator (AWG)** — plays back **any** waveform you define
  point-by-point (a captured glitch, a modulated signal, a specific test pattern).
  Maximum flexibility.
- **RF signal generator** — high-frequency, spectrally pure sources with precise
  level control and modulation, for RF/wireless test.
- **DC power supplies** — stable, adjustable DC; bench supplies add **current
  limiting** (set a max current to protect a circuit under test) and often
  **constant-voltage/constant-current** modes.
- **SMU (Source-Measure Unit)** — sources voltage **and** measures current (or vice
  versa) simultaneously and precisely — ideal for **I–V curves** of devices (diodes,
  transistors, solar cells).

**Source characteristics that bite you:**

- **Output impedance.** A generator is often specified into a **50 Ω** load (the
  source's own impedance). Drive a high-impedance input and the actual voltage is
  **2×** the set value (the source expected a 50 Ω divider) — a common
  amplitude-doubling surprise. Match impedances or account for it (ties to the SI
  transmission-line lessons).
- **Loading & regulation** — a real source's output sags under load; a good supply
  **regulates** (holds voltage as current changes).
- **Purity & distortion** — a "sine" has harmonics; an RF source has phase noise.
  For sensitive tests the source's own imperfections set the floor.

**Current limiting is your friend.** Setting a power supply's current limit before
powering a new board turns a wiring mistake from a destroyed prototype (and smoke)
into a harmless "supply went into CC mode" — standard practice when bringing up
hardware.

The principle: a measurement is only as good as the **stimulus** behind it. Know
your source's **impedance, regulation, and purity**, set **current limits** for
safety, and choose the right generator (function/AWG/RF/SMU) for the test — so that
when you measure the response, you're seeing the **circuit's** behaviour, not the
source's artifacts.
