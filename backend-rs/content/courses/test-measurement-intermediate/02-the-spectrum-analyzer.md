# The spectrum analyzer

Where an oscilloscope shows **voltage vs time**, a **spectrum analyzer** shows
**power vs frequency** — the signal's spectral content. It's indispensable for RF,
EMC (you met it there), distortion, noise, and anything where *what frequencies are
present and at what level* is the question.

**Two architectures:**

- **Swept (superheterodyne)** — sweeps a narrow filter across the frequency range,
  measuring power in each slice. Huge frequency range and dynamic range; the
  classic RF instrument.
- **FFT-based** — digitizes the signal and computes the spectrum by **FFT** (like a
  scope's math). Fast, captures everything at once (good for transients), but
  limited by the digitizer's bandwidth. Modern analyzers blend both.

**The key settings (and their trade-offs):**

- **RBW (Resolution Bandwidth)** — the width of the analysis filter / FFT bin. It
  sets **frequency resolution** (can you separate two close tones?) **and** the
  **noise floor**: a **narrower RBW** resolves finer detail and **lowers the noise
  floor** (less noise power per bin → see smaller signals) — but **sweeps slower**.
  The fundamental RBW trade-off: **resolution & sensitivity vs speed**.
- **VBW (Video Bandwidth)** — smooths the trace to average noise and reveal signals
  near the floor.
- **Span & center frequency** — the window you view.
- **Reference level & attenuation** — set the top of the display and protect the
  input; too little attenuation overloads and creates **false (intermodulation)
  products**.

**What you read off it:**

- **Dynamic range** — the span from the largest signal to the noise floor you can
  measure simultaneously; limited by the analyzer's own distortion and noise.
- **Harmonics & spurs** — a "pure" tone shows harmonics (distortion) and spurious
  products; their level vs the fundamental quantifies signal quality (THD, SFDR).
- **Noise floor & phase noise** — the skirt around a carrier reveals phase noise
  (advanced course).

The mental model: a spectrum analyzer trades **time information for frequency
information** (you see *what frequencies*, not *when*) — the Fourier counterpart of
the scope. Choosing **RBW** is the core skill: narrow to resolve and sensitise,
wide to go fast. Misreading the **noise floor as signal**, or overloading the input
into false products, are the classic mistakes the careful engineer avoids.
