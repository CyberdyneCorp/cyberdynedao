# Quality metrics that matter

Metrics make quality manageable — but only the *right* ones. Four that recur in
every serious quality program:

- **MTBF — mean time between failures.** Total operating time ÷ number of
  failures. Higher = more **reliable**.
- **MTTR — mean time to repair/recover.** Total downtime ÷ number of incidents.
  Lower = you **recover** faster.
- **Availability** — the fraction of time the system is up:

$$
A = \frac{MTBF}{MTBF + MTTR}
$$

- **Defect Removal Efficiency (DRE)** — of all the defects that existed, what
  fraction did you catch *before* release:

$$
DRE = \frac{defects\ found\ before\ release}{defects\ found\ before + after\ release}
$$

```mermaid
flowchart LR
  MTBF["MTBF (reliability)"] --> AV["Availability = MTBF / (MTBF + MTTR)"]
  MTTR["MTTR (recovery)"] --> AV
  DRE["DRE (pre-release catch rate)"] --> Q["Process quality signal"]
```

Availability is dominated by how fast you *recover*, not just how rarely you
fail — watch how availability climbs as MTTR shrinks (here for a fixed
MTBF of 200 hours):

```plot
{"title": "Availability vs MTTR (MTBF fixed at 200h)", "xLabel": "MTTR (hours)", "yLabel": "availability", "xRange": [0, 50], "yRange": [0, 1.05], "functions": [{"expr": "200 / (200 + x)", "label": "A = 200/(200+MTTR)", "color": "#16a34a"}]}
```

Use these together: MTBF/availability describe the *product's* runtime quality;
DRE describes how good your *process* is at catching defects early. A high DRE
means few bugs escape to users — the closest thing to a quality scoreboard.
You'll compute all four in the next lab.
