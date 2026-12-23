# A concurrent assertion checks a TEMPORAL property over clock cycles. Here:
# 'every req must be followed by ack within 2 cycles' (req |-> ##[1:2] ack).
# We check the property over a signal trace and report violations. Pure builtins.

# Trace of (req, ack) sampled each clock cycle.
trace = [
    (1, 0),   # 0: req asserted
    (0, 1),   # 1: ack -> satisfies the req at cycle 0
    (0, 0),   # 2
    (1, 0),   # 3: req asserted
    (0, 0),   # 4: no ack
    (0, 0),   # 5: still no ack -> VIOLATION for req at cycle 3
    (1, 0),   # 6: req asserted
    (0, 1),   # 7: ack -> satisfies req at cycle 6
]

window = 2     # ack must arrive within 1..2 cycles after req
violations = []
req_cycles = []
for i in range(len(trace)):
    req = trace[i][0]
    if req == 1:
        req_cycles.append(i)
        satisfied = False
        for j in range(i + 1, min(i + 1 + window, len(trace))):
            if trace[j][1] == 1:        # ack found in the window
                satisfied = True
                break
        if not satisfied:
            violations.append(i)

print("property: req |-> ##[1:%d] ack" % window)
print("req asserted at cycles:", req_cycles)
if violations:
    for c in violations:
        print("  *** ASSERTION FAILED: req at cycle %d got no ack within %d cycles" % (c, window))
else:
    print("  all requests acknowledged in time")
print()
print("result:", "PASS" if not violations else "FAIL (%d violation)" % len(violations))
print("the assertion fires AT the offending cycle -> bug localized to its source.")
