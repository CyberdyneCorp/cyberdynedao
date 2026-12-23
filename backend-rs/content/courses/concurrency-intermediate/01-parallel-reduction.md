# Summing N numbers sequentially takes N-1 dependent adds. A PARALLEL REDUCTION
# combines pairs simultaneously, halving the count each 'level' -> only log2(N)
# steps. We simulate the tree of parallel additions. Pure builtins.

values = [3, 1, 7, 0, 4, 1, 6, 3]      # 8 values
print("input:", values)
print("sequential sum needs", len(values) - 1, "dependent adds")
print()

level = 0
current = values
while len(current) > 1:
    nxt = []
    i = 0
    while i < len(current):
        if i + 1 < len(current):
            nxt.append(current[i] + current[i + 1])   # this pair adds in PARALLEL
        else:
            nxt.append(current[i])                    # odd one carries up
        i = i + 2
    level = level + 1
    print("after parallel level", level, ":", nxt)
    current = nxt

print()
print("reduced sum:", current[0], "in", level, "parallel levels (log2 of", len(values), ")")
# Each level's additions are independent -> done at once on many cores/GPU lanes.
# This log-depth tree is THE pattern behind parallel sum, max, min, dot-product...
