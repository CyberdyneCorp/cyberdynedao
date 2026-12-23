# Build a small quality scorecard from raw numbers — builtins only.

# --- Reliability & recovery ---
# in a real program you'd pull these from monitoring/incident tooling
operating_hours = 4000
failures = 8
downtime_hours = 20
incidents = 8

mtbf = operating_hours / failures            # mean time between failures
mttr = downtime_hours / incidents            # mean time to repair
availability = mtbf / (mtbf + mttr)          # the availability formula

print("MTBF        :", round(mtbf, 2), "h")
print("MTTR        :", round(mttr, 2), "h")
print("Availability:", round(availability, 5),
      "(", round(availability * 100, 3), "% )")

# Availability is between 0 and 1; faster recovery (lower MTTR) raises it.
assert 0.0 < availability < 1.0
assert availability > 0.99, "with MTBF 500h and MTTR 2.5h, availability should exceed 99%"
print("availability sanity check ✓")

# --- Defect Removal Efficiency: how many defects we caught before release ---
defects_before_release = 142
defects_after_release = 18                    # escaped to users
total_defects = defects_before_release + defects_after_release
dre = defects_before_release / total_defects

print()
print("Defects caught before release:", defects_before_release)
print("Defects escaped to users     :", defects_after_release)
print("DRE =", round(dre, 4), "(", round(dre * 100, 2), "% )")

# Higher DRE = a better process at catching defects early. Industry-strong is >90%.
assert 0.0 < dre <= 1.0
strong_process = dre > 0.85
print("strong defect-removal process:", strong_process)
assert strong_process, "DRE should be above 0.85 for a healthy process"
print("DRE check passed ✓")

# --- Roll it into a simple letter grade (all logic inline, no helper calls) ---
score = 0
if availability > 0.99:
    score = score + 1
if availability > 0.999:
    score = score + 1
if dre > 0.85:
    score = score + 1
if dre > 0.92:
    score = score + 1
grades = ["D", "C", "B", "A", "A+"]
grade = grades[score]
print()
print("Scorecard points:", score, "/ 4  ->  grade:", grade)
