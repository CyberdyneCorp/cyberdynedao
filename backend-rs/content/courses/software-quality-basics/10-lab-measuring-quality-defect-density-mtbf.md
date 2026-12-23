# Two foundational quality metrics, computed from scratch — no imports.
# A metric turns an abstract attribute into a trackable number.

# --- 1) DEFECT DENSITY = defects / size (per 1000 lines of code, KLOC) ---
# in a real program you'd read these from your tracker / repo stats
defects_found = 37
lines_of_code = 24500
kloc = lines_of_code / 1000.0
defect_density = defects_found / kloc          # defects per KLOC

print("Defect density")
print("  defects:", defects_found, " size:", lines_of_code, "LOC")
print("  =", round(defect_density, 3), "defects / KLOC")

# Lower is better. Compare two releases to see if quality is improving.
release_a = 37 / (24500 / 1000.0)
release_b = 22 / (26100 / 1000.0)
improved = release_b < release_a
print("  release A:", round(release_a, 3), " release B:", round(release_b, 3))
assert improved, "release B should have lower defect density"
print("  density dropped from A to B ✓")

# --- 2) MTBF = mean time between failures (a RELIABILITY metric) ---
# Total operating time divided by the number of failures observed.
# in a real program you'd compute total uptime from monitoring logs
total_operating_hours = 8760     # one year of running
failures = 12
mtbf = total_operating_hours / failures
print()
print("MTBF (mean time between failures)")
print("  operating hours:", total_operating_hours, " failures:", failures)
print("  MTBF =", round(mtbf, 1), "hours between failures")

# Higher MTBF = more reliable. Convert to days for a human-readable view.
mtbf_days = mtbf / 24.0
print("  ≈", round(mtbf_days, 1), "days between failures")
assert mtbf > total_operating_hours / 20, "with 12 failures/yr, MTBF must exceed 438h"
print("  reliability check passed ✓")

# Takeaway: defect density tracks how buggy the code is per unit of size;
# MTBF tracks how long it runs before it fails. Track both over releases.
