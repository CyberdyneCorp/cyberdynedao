# A SCAN (prefix sum) turns [a,b,c,d] into running totals [a, a+b, a+b+c, ...].
# It looks sequential, but the Hillis-Steele algorithm does it in log2(N) PARALLEL
# steps: at step with offset d, every element adds the element d positions back.
# Scan is a fundamental GPU primitive (stream compaction, sorting, histograms).

data = [3, 1, 7, 0, 4, 1, 6, 3]
print("input:                ", data)

out = list(data)
offset = 1
step = 0
while offset < len(out):
    nxt = list(out)                       # all updates of a step happen 'at once'
    for i in range(len(out)):
        if i >= offset:
            nxt[i] = out[i] + out[i - offset]   # add neighbour 'offset' back
    out = nxt
    step = step + 1
    print("after step", step, "(offset", offset, "):", out)
    offset = offset * 2

print()
print("inclusive prefix sums:", out)
print("done in", step, "parallel steps (log2 of", len(data), ") vs", len(data) - 1, "sequential adds")
# Each step's element updates are independent -> mapped onto parallel GPU threads.
