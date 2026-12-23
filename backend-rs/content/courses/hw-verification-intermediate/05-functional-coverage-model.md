# Functional coverage measures WHICH scenarios were exercised. We define bins
# for opcode and operand-magnitude, plus their CROSS (every op x every magnitude),
# run stimulus, and report coverage % and the holes. Pure builtins.

opcodes = ["ADD", "SUB", "AND", "OR"]
magnitudes = ["zero", "small", "large"]

# Build the cross-coverage bins (opcode x magnitude) and zero the hit counts.
cov = {}
for op in opcodes:
    for mag in magnitudes:
        cov[(op, mag)] = 0

def magnitude_of(value):
    if value == 0:
        return "zero"
    if value < 8:
        return "small"
    return "large"

# Some stimulus (op, operand) -- note it never exercises certain combinations.
stimulus = [
    ("ADD", 0), ("ADD", 5), ("ADD", 12), ("SUB", 9), ("SUB", 0),
    ("AND", 3), ("OR", 14), ("OR", 6), ("ADD", 15), ("SUB", 4),
]
for op, val in stimulus:
    key = (op, magnitude_of(val))
    cov[key] = cov[key] + 1

# Coverage = bins hit / total bins.
total = 0
hit = 0
holes = []
for key in cov:
    total = total + 1
    if cov[key] > 0:
        hit = hit + 1
    else:
        holes.append(key)

print("functional coverage (opcode x magnitude cross):")
print("  bins hit: %d of %d  ->  %.0f%% coverage" % (hit, total, 100.0 * hit / total))
print("  coverage HOLES (scenarios never exercised):")
for key in holes:
    print("    ", key)
print()
print("the holes tell you EXACTLY what stimulus to add (directed tests or steering)")
print("to reach closure -- e.g. an AND with a 'large' operand was never tested.")
