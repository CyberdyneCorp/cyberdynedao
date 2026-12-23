# Standardization and quality control

A test result means nothing without a **standard** to compare it to.
**Standardization** defines *how* to test, *what* the limits are, and *how*
to decide acceptance - so that "C30 concrete" or "CA-50 steel" means the
same thing to the supplier, the engineer and the inspector.

The main standards bodies you will meet:

- **ABNT / NBR** - the Brazilian standards (Associacao Brasileira de
  Normas Tecnicas). NBR 6118 (concrete structures), NBR 7480 (rebar), NBR
  15270 (ceramic blocks), NBR 7190 (timber).
- **ASTM** - the widely used US standards (e.g. C39 concrete, A615 rebar,
  C270 mortar).
- **ISO** and **EN (Eurocode)** - international and European standards.

**Quality control (QC)** is the on-the-ground activity of keeping the real
material within those limits. It runs across three phases:

- **Reception (incoming)** - inspect and test materials as they arrive;
  reject non-conforming lots (a cement past its shelf life, out-of-grade
  sand).
- **Process** - control the work as it happens: mix proportions, the
  concrete **slump test** for workability, curing, molding test specimens.
- **Acceptance** - test hardened specimens against the spec and apply a
  **statistical acceptance criterion**, because materials naturally vary.

Acceptance is **statistical**, not pass-on-one-sample:

```text
Statistical acceptance of concrete (NBR 12655)
----------------------------------------------
Sample the batch, cast n cylinders, test at 28 days, then:

  mean strength     fcm = average of the n results
  standard dev      s   = scatter of the results
  characteristic    fck,est = fcm - 1.65 * s   (5% fractile)

Accept the lot only if:   fck,est  >=  fck,specified

Example: specified fck = 25 MPa
  results give fcm = 31 MPa, s = 3 MPa
  fck,est = 31 - 1.65 * 3 = 26.05 MPa  >=  25 MPa   ->  ACCEPT
```

```mermaid
graph TD
    STD["Standards ABNT NBR ASTM ISO"] --> LIMITS["Define tests and limits"]
    LIMITS --> QC["Quality control on site"]
    QC --> RECV["Reception inspect incoming"]
    QC --> PROC["Process slump and curing"]
    QC --> ACC["Acceptance test specimens"]
    ACC --> STAT["Statistical criterion fck"]
    STAT --> DECIDE["Accept or reject the lot"]
```

Remember: standards make a spec **objective and shared**, and quality
control - reception, process, and **statistical acceptance** - keeps the
delivered material inside those limits despite natural variation.
