# Analytical methods and quality control (QA and QC)

A number without quality control is just a rumor. **Analytical methods**
must be standardized and their results checked, or you cannot know whether
a reading reflects the water or a mistake. Two ideas underpin this:

- **QA (Quality Assurance)** - the whole management system: documented,
  validated methods, trained analysts, accredited labs (ISO/IEC 17025).
- **QC (Quality Control)** - the specific field and bench checks that catch
  error in each batch.

Use **recognized methods** - *Standard Methods for the Examination of
Water and Wastewater*, EPA methods, and **ABNT NBR** procedures - so
results are comparable and defensible. Common instruments: titration
(alkalinity, DO Winkler), spectrophotometry (nutrients, metals color
reactions), ion chromatography, and ICP for trace metals.

The core **QC samples** each catch a different error:

| QC sample        | What it catches                                  |
| ---------------- | ------------------------------------------------ |
| Method blank     | Contamination from reagents or glassware         |
| Duplicate        | Precision - random scatter of the method         |
| Matrix spike     | Recovery and matrix interference (accuracy)      |
| Calibration std  | Instrument drift against known concentrations    |
| Field blank      | Contamination during sampling and transport      |

Two numbers summarize batch quality. **Spike recovery** checks accuracy;
acceptance is often **80-120 percent**:

```text
Percent recovery = (spiked_result - sample_result) / spike_added * 100

Worked example:
  sample_result  = 5.0 mg/L
  spiked_result  = 14.0 mg/L
  spike_added    = 10.0 mg/L
  recovery = (14.0 - 5.0) / 10.0 * 100 = 90 percent  -> acceptable
```

**Relative Percent Difference (RPD)** on duplicates checks precision:

```text
RPD = |value1 - value2| / ((value1 + value2)/2) * 100

  duplicates 20 and 22 mg/L:
  RPD = |20 - 22| / 21 * 100 = 2/21 * 100 = 9.5 percent  -> good precision
```

Below the numbers lie the **detection limits**: the **MDL** (method
detection limit) is the lowest concentration reliably distinguished from
zero, and results below it are reported as *not detected*, not as zero.

```mermaid
graph TD
    METHOD["Standardized method"] --> CALIB["Calibrate instrument"]
    CALIB --> RUN["Analyze samples"]
    RUN --> QC["Run QC blanks duplicates spikes"]
    QC --> CHECK["Recovery and RPD within limits"]
    CHECK --> ACCEPT["Report results"]
    CHECK --> REJECT["Out of limits reanalyze batch"]
```

Remember: QA is the system and QC the checks - blanks for contamination,
duplicates for precision, spikes for accuracy - and results below the
detection limit are *not detected*, never a bare zero.
