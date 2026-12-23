# Constrained-random verification generates RANDOM but LEGAL stimulus. The
# simulator has a constraint solver; here we emulate randomness with a determin-
# istic LCG (the sandbox has no random module) and reject values that violate the
# constraints. Pure builtins.

def lcg(state):
    # Linear congruential generator: deterministic pseudo-randomness.
    return (1103515245 * state + 12345) & 0x7FFFFFFF

ops = ["ADD", "SUB", "AND", "OR"]
state = 42

# Constraints: opcode is legal, operands 0..15, and a < b (a 'legal' transaction).
generated = []
attempts = 0
while len(generated) < 10:
    attempts = attempts + 1
    state = lcg(state)
    op = ops[state % 4]
    state = lcg(state)
    a = state % 16
    state = lcg(state)
    b = state % 16
    if a < b:                       # constraint check (solver would guarantee this)
        generated.append((op, a, b))

print("constrained-random transactions (op, a, b) with a < b:")
for g in generated:
    print("  ", g)
print()
print("generated %d legal transactions in %d attempts (%d rejected by the a<b constraint)"
      % (len(generated), attempts, attempts - len(generated)))

# Notice the spread of opcodes/values explores combinations no one hand-picked.
op_counts = {}
for op in ops:
    op_counts[op] = 0
for g in generated:
    op_counts[g[0]] = op_counts[g[0]] + 1
print("opcode spread:", op_counts, "-> random exploration across the legal space")
