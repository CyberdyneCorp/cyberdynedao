# Decibels & EMC units

EMC engineers live in **decibels** and **dB-referenced units**, because emissions
span an enormous dynamic range and limits/measurements are specified that way.
Getting fluent in these units is step one.

**The decibel** is a **logarithmic ratio**. For power and for field/voltage
quantities respectively:

$$ \text{dB} = 10\log_{10}\frac{P_1}{P_2} = 20\log_{10}\frac{V_1}{V_2} $$

(The 20 vs 10 is because power ∝ voltage².) Logs turn the huge ranges into
manageable numbers and turn **multiplication into addition** — gains and losses
along a path simply **add** in dB.

**dB-referenced absolute units** (the EMC staples) fix a reference so an absolute
quantity becomes a single dB number:

- **dBµV** — voltage relative to 1 microvolt: `dBµV = 20·log10(V / 1µV)`. So
  1 mV = 60 dBµV, 1 V = 120 dBµV.
- **dBµV/m** — electric **field strength** relative to 1 µV/m (radiated-emission
  limits are in dBµV/m at a measured distance, e.g. 3 m or 10 m).
- **dBµA** — current relative to 1 µA. **dBm** — power relative to 1 mW.

**Why this is so convenient in EMC:**

- **Limits and measurements compare by subtraction.** Margin = limit − measured
  (in dB). A reading **6 dB under** the limit means **half** the allowed field;
  EMC sign-off targets a comfortable margin (often ≥ 6 dB).
- **Path effects add.** Source level − shielding (dB) − filter attenuation (dB) +
  antenna factor … all just add up.
- **Useful anchors:** **6 dB ≈ ×2** (voltage/field), **20 dB = ×10**,
  **−3 dB = half power**.

A subtlety unique to EMC: **detectors**. The same signal reads differently under a
**peak**, **quasi-peak (QP)**, or **average** detector — QP weights by repetition
rate to model how annoying interference is to radio reception, and most CISPR
limits are **quasi-peak**. So a measurement is "X dBµV/m, quasi-peak."

The practical upshot: comfortable EMC reasoning means **thinking in dB** — adding
path losses, reading margins by subtraction, and converting between µV and dBµV
without a second thought. You'll build that muscle in the next lab.
