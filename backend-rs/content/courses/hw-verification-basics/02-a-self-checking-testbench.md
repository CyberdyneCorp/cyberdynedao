# A testbench drives stimulus into the DUT and CHECKS each output against an
# independent reference model (golden model) -> self-checking, no human needed.
# Here the 'DUT' is a 4-bit ALU; the reference computes the expected result.
# Pure builtins.

# --- DUT under test (imagine this is the RTL; one operation has a BUG) ---
def dut_alu(op, a, b):
    if op == "ADD":
        return (a + b) & 0xF
    if op == "SUB":
        return (a - b) & 0xF
    if op == "AND":
        return a & b
    if op == "OR":
        return (a | b) - 1        # <-- injected BUG (should be a | b)
    return 0

# --- Independent reference model (the spec, implemented separately) ---
def reference_alu(op, a, b):
    if op == "ADD":
        return (a + b) % 16
    if op == "SUB":
        return (a - b) % 16
    if op == "AND":
        return a & b
    if op == "OR":
        return a | b
    return 0

vectors = [("ADD", 3, 4), ("SUB", 2, 5), ("AND", 12, 10), ("OR", 8, 1), ("OR", 4, 2), ("ADD", 15, 1)]
fails = 0
print(" op    a   b   DUT   ref   result")
for op, a, b in vectors:
    got = dut_alu(op, a, b)
    exp = reference_alu(op, a, b)
    ok = got == exp
    if not ok:
        fails = fails + 1
    print(" %-4s  %2d  %2d   %2d    %2d    %s" % (op, a, b, got, exp, "PASS" if ok else "*** FAIL ***"))

print()
print("result:", "ALL PASS" if fails == 0 else ("%d FAILURE(S) -> the OR op is broken" % fails))
print("the checker found the bug automatically by comparing DUT vs reference.")
