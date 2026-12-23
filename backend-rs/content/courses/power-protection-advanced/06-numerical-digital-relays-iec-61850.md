# Numerical/digital relays & IEC 61850

Protection has passed through three eras: **electromechanical** (induction discs,
1900s–), **static/solid-state** (analogue electronics, 1960s–), and today's
**numerical (digital) relays** — microprocessor devices that **sample** the CT/VT
waveforms, run a DSP/phasor estimator, and execute the protection logic in
**software**.

What numerical relays add:

- **Multi-function** — one device runs distance, overcurrent, differential, etc.,
  selected by setting.
- **Self-monitoring** — they detect their own failures and alarm.
- **Disturbance recording / event logs** for post-fault analysis.
- **Communications** — they report and can be coordinated over a network.
- **Adaptive settings** that follow the system state.

**IEC 61850** is the standard that turns a substation into a network. Instead of
copper wiring per signal, devices (**IEDs**) exchange standardised messages over
Ethernet:

- **GOOSE** — fast, multicast status/trip messages between IEDs (e.g. a breaker-
  fail or interlock signal in milliseconds), replacing hard-wired trip contacts.
- **Sampled Values (SV)** — digitised CT/VT samples streamed from a **merging
  unit** in the yard, so relays no longer need analogue CT wiring (the *process
  bus*).
- A standard **data model** (logical nodes like `PTOC`, `PDIS`, `XCBR`) and **SCL**
  configuration files make IEDs from different vendors interoperate.

```mermaid
flowchart TB
  CTVT["CT / VT in yard"] --> MU["merging unit"]
  MU -- "Sampled Values (process bus)" --> IED1["protection IED"]
  IED1 -- "GOOSE trip / interlock (station bus)" --> IED2["bay controller / other IED"]
  IED1 --> CB["circuit breaker (XCBR)"]
  IED1 --> SCADA["station SCADA / engineering"]
```

The benefits — less copper, testability, interoperability — come with new
concerns: **time synchronisation** (PTP/IEEE 1588 for SV), **network determinism**
and **cyber-security**.

**Next:** what happens when the sources are inverters, not machines.
