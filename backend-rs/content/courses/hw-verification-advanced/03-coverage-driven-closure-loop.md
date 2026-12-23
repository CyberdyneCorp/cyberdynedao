# Coverage-driven verification: keep generating constrained-random stimulus
# until functional coverage CLOSES (every bin hit), then stop. Watch how the
# common bins fill fast but the last (rare) bin takes many more tests. Uses an LCG.

def lcg(state):
    return (1103515245 * state + 12345) & 0x7FFFFFFF

# 8 functional bins to cover; bin 7 is RARE (only hit by a narrow value) to show
# the diminishing-returns tail of coverage closure.
num_bins = 8
bins = {}
for b in range(num_bins):
    bins[b] = 0

state = 99
tests = 0
covered = 0
milestones = []
while covered < num_bins and tests < 100000:
    state = lcg(state)
    r = state % 100
    # Map most of the range to bins 0..6, but reserve a tiny slice for the rare bin 7.
    if r < 98:
        target = r % 7              # common bins 0..6
    else:
        target = 7                  # rare bin (only ~2% of the time)
    bins[target] = bins[target] + 1
    tests = tests + 1
    new_covered = 0
    for b in bins:
        if bins[b] > 0:
            new_covered = new_covered + 1
    if new_covered > covered:
        milestones.append((new_covered, tests))
    covered = new_covered

print("coverage milestones (bins covered, tests needed):")
for c, t in milestones:
    print("  %d/%d bins covered after %d tests" % (c, num_bins, t))
print()
print("CLOSED: all %d bins hit after %d random tests" % (num_bins, tests))
print("bin hit counts:", dict(bins))
print("note the tail: the first 7 bins close quickly; the RARE bin 7 dominates the")
print("run -> in practice you'd write a DIRECTED test for it instead of waiting.")
