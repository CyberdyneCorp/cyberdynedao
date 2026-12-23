
# Potentiometry & ion-selective electrodes

Electroanalytical methods read chemistry as a voltage or current.
**Potentiometry** measures the potential of an indicator electrode at
(essentially) zero current, relative to a stable reference. For a redox or
ion-sensing electrode the response follows the **Nernst equation**:

$$E = E^{\circ} - \frac{RT}{nF}\ln Q
   \;=\; E^{\circ} - \frac{0.0592}{n}\log_{10}Q \quad(\text{at }25\,^{\circ}\text{C}),$$

so potential is **linear in the log of activity**. The glass **pH electrode** is
the everyday example: its potential changes about −59 mV per pH unit.
**Ion-selective electrodes (ISEs)** extend this to F⁻, K⁺, Ca²⁺ and many others
with selective membranes.

Because the signal is logarithmic, calibration is a line of $E$ versus
$\log c$:

```plot
{"title": "Nernstian electrode response", "xLabel": "log(concentration)", "yLabel": "potential E (mV)", "xRange": [-6, 0], "yRange": [-100, 280], "grid": true, "functions": [{"expr": "-59*x", "label": "E vs log c (n=1)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  IND["Indicator electrode (e.g. ISE)"] --> CELL["Electrochemical cell (sample)"]
  REF["Reference electrode"] --> CELL
  CELL --> V["High-impedance voltmeter"]
  V --> E["E -> activity via Nernst"]
```

A key strength is that potentiometry senses **activity**, not just
concentration; ionic strength buffers (e.g. TISAB for fluoride) keep activity
coefficients constant so readings track concentration.

**Next:** sweeping the potential — voltammetry.
