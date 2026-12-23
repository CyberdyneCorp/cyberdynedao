# The oscilloscope

The **oscilloscope** shows **voltage vs time** — the window into what signals
*actually* do (edges, glitches, ringing, timing). It's the central debugging
instrument, and its specs directly determine what you can and can't trust.

**The specs that matter most:**

- **Bandwidth** — the frequency at which the scope attenuates a signal by −3 dB
  (to ~70%). The **#1 spec**. To measure a signal faithfully you need bandwidth
  **well above** its content — including its **edges** (rise-time/bandwidth from the
  SI track: a scope's rise time ≈ 0.35/BW). Rule of thumb: scope BW ≥ **5×** the
  highest signal frequency (or fast enough for the **edge**, not just the clock).
- **Sample rate (Sa/s)** — how often the ADC samples. Must satisfy **Nyquist**
  (> 2× the highest frequency) and in practice **≫** that (≥ 5×) to render edges and
  avoid **aliasing** (next lab). Bandwidth and sample rate are different specs — both
  must be adequate.
- **Memory depth** — how many samples it can store. Determines how long a window you
  can capture **while keeping a high sample rate** (capture time = memory ÷ sample
  rate).
- **Vertical resolution** — ADC bits (8-bit is typical; 12-bit "high-res" scopes
  exist) — the voltage granularity.

**Probing is part of the measurement** (next course goes deeper):

- A **10× passive probe** divides the signal by 10 but raises input impedance and
  lowers capacitance — better for high frequency; you must **compensate** it
  (adjust the trimmer using the cal square wave) or edges read wrong.
- The **ground lead** matters enormously at high speed: a long ground clip adds
  inductance that makes edges **ring** — an artifact of the *probe*, not the signal.

**Triggering** is what turns a chaotic blur into a stable display: the scope starts
each sweep when a condition is met (**edge** at a level, **pulse width**, **serial
pattern**, etc.). Mastering triggers — edge, holdoff, single-shot for capturing a
rare glitch — is most of practical scope skill.

The key cautions: a scope shows you the signal **as filtered by its bandwidth, its
sample rate, and your probe** — measure a fast edge with too little bandwidth or a
bad ground lead and you'll measure the *instrument*, not the circuit. Knowing those
limits is what makes scope readings trustworthy. You'll see aliasing — a sample-rate
failure — next.
