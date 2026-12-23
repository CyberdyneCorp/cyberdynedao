# Score an organisation's process maturity from yes/no practice answers,
# CMMI-style (1 Initial .. 5 Optimizing). Builtins only, fully self-contained.

# Each level is "achieved" only if its key practices are in place AND every
# lower level is also achieved (maturity is cumulative — you can't skip levels).
# in a real assessment these come from interviews/evidence, not literals.
practices = {
    2: True,   # Managed: projects planned, tracked; requirements managed
    3: True,   # Defined: processes standardised org-wide
    4: True,   # Quantitatively Managed: measurement & statistical control
    5: False,  # Optimizing: continuous improvement, causal analysis
}

# Walk levels 2..5; stop at the first gap. Level 1 (Initial) is the floor.
level = 1
for lvl in [2, 3, 4, 5]:
    if practices[lvl]:
        level = lvl
    else:
        break   # cumulative: a missing level caps maturity here

names = {
    1: "Initial",
    2: "Managed",
    3: "Defined",
    4: "Quantitatively Managed",
    5: "Optimizing",
}
print("Assessed CMMI maturity level:", level, "-", names[level])

# Even though level 4 practices are present, the level-5 gap caps us at 4.
assert level == 4, "a gap at level 5 must cap maturity at 4 (cumulative model)"
print("cumulative-model check ✓ (level-5 gap caps at 4)")

# --- Turn the per-level answers into a readiness percentage toward level 5 ---
achieved = 0
for lvl in [2, 3, 4, 5]:
    if practices[lvl]:
        achieved = achieved + 1
readiness = achieved / 4.0
print("Practice areas in place:", achieved, "/ 4  ->",
      round(readiness * 100, 1), "% toward Optimizing")

# --- Recommend the next focus area (the first unmet level) ---
focus_level = None
for lvl in [2, 3, 4, 5]:
    if not practices[lvl]:
        focus_level = lvl
        break
if focus_level is None:
    print("Next focus: sustain level 5 (continuous improvement)")
else:
    print("Next focus: reach level", focus_level, "-", names[focus_level])

assert focus_level == 5
print("recommendation check ✓")
# Takeaway: maturity scoring is cumulative — invest in the lowest unmet level.
