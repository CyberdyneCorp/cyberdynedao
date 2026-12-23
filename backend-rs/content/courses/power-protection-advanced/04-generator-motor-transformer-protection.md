# Generator, motor & transformer protection

Big plant items each have a tailored protection package, far richer than line
overcurrent.

## Generators

A generator is a source *and* an expensive machine, so it is heavily protected:

- **Differential (87G)** — fast clearing of internal stator faults.
- **Stator earth-fault** — 95–100% coverage using neutral and third-harmonic
  measurements.
- **Loss-of-field (40)** — excitation lost → it absorbs reactive power and can
  lose synchronism.
- **Reverse power (32)** — it motors when the prime mover fails.
- **Negative-sequence (46)** — unbalance overheats the rotor; limited by an
  $I_2^2 t$ withstand.
- **Over/under-frequency, over-excitation (V/Hz, 24)**.

## Motors

- **Thermal overload** (an $I^2t$ model of winding heating),
- **Locked rotor / stall**, **unbalance / single-phasing** (negative sequence),
- **Undervoltage** and **too-frequent starts**.

## Transformers

- **Percentage differential (87T)** with **2nd-harmonic** inrush restraint and
  **5th-harmonic** over-excitation restraint, plus ratio/phase compensation.
- **Restricted earth fault (REF)** for sensitive ground-fault coverage.
- **Buchholz / gas relay** — mechanical, senses gas from internal arcing in
  oil-filled units.
- **Overcurrent backup** and **winding/oil temperature**.

```mermaid
flowchart TB
  GEN["generator"] --> P87["87G differential"]
  GEN --> P40["40 loss-of-field"]
  GEN --> P46["46 negative-seq"]
  GEN --> P32["32 reverse power"]
  TX["transformer"] --> T87["87T differential + 2nd harmonic"]
  TX --> REF["restricted earth fault"]
  TX --> BUCH["Buchholz gas relay"]
```

These functions historically meant a rack of devices; in a numerical relay they
are all software elements sharing the same CT/VT inputs — the subject of the next
lesson.

**Next:** numerical relays and the IEC 61850 substation.
