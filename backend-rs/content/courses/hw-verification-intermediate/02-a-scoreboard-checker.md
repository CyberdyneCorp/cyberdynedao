# A SCOREBOARD checks the DUT: it holds expected results (from the reference
# model) and compares them, in order, against the transactions the monitor
# observed -- reporting matches and the exact mismatches. Pure builtins.

# The monitor observed these DUT output transactions (id, value):
observed = [(0, 6), (1, 14), (2, 0), (3, 12), (4, 0)]

# The reference model predicts the expected value for each id (e.g. double & 4-bit):
inputs = [3, 7, 0, 15, 8]
expected = []
for idx in range(len(inputs)):
    expected.append((idx, (inputs[idx] * 2) & 0xF))

# Scoreboard compare: match observed against expected by id.
exp_map = {}
for tid, val in expected:
    exp_map[tid] = val

matches = 0
mismatches = []
for tid, got in observed:
    want = exp_map.get(tid, None)
    if want is not None and got == want:
        matches = matches + 1
    else:
        mismatches.append((tid, got, want))

print("scoreboard report:")
print("  transactions checked:", len(observed))
print("  matches:", matches)
for tid, got, want in mismatches:
    print("  MISMATCH id=%d: DUT=%d expected=%d" % (tid, got, want))
print()
print("verdict:", "PASS" if not mismatches else "FAIL (%d mismatch) -> id 3: 15*2&0xF should be 14, DUT gave 12" % len(mismatches))
