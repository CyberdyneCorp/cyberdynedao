# Power-electronic converters for drives

The converter is what makes a drive *controllable* — it shapes the voltage and
current delivered to the motor. A typical AC drive has two stages around a DC
link:

```mermaid
flowchart LR
    AC[3-phase AC mains] --> REC[Rectifier<br/>AC → DC]
    REC --> DCL[DC link<br/>capacitor]
    DCL --> INV[Inverter<br/>DC → variable AC]
    INV --> M[Motor]
```

- **Rectifier** — converts fixed AC mains into a roughly constant **DC-link**
  voltage. A simple diode bridge is cheap but one-directional; an active
  front-end allows power to flow back.
- **DC link** — a capacitor (and sometimes inductor) that stiffens the DC
  voltage and buffers energy between the two stages.
- **Inverter** — six switches (IGBTs or MOSFETs) chop the DC link to synthesise
  **variable-voltage, variable-frequency** AC for the motor. This is where speed
  control happens.

The switches are turned on and off thousands of times per second; by varying the
*fraction of time* each switch is on (its **duty cycle**) the inverter controls
the average voltage applied. The next courses unpack exactly how.

For a DC-motor drive the inverter is replaced by a simpler **DC chopper** that
varies the average armature voltage, but the principle — switching to control an
average — is identical.

**Next:** running the motor in all four quadrants.
