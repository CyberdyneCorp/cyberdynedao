# Searching and sorting, iteratively (Python).

a = [11, 3, 25, 7, 19, 2, 14, 9]

# INSERTION SORT (in place, O(n^2)) — count the comparisons.
comparisons = 0
for i in range(1, len(a)):
    key = a[i]
    j = i - 1
    while j >= 0 and a[j] > key:
        comparisons = comparisons + 1
        a[j + 1] = a[j]
        j = j - 1
    a[j + 1] = key
print("sorted:", a, " comparisons:", comparisons)

# BINARY SEARCH on the now-sorted array (O(log n)).
target = 14
lo, hi, steps, found = 0, len(a) - 1, 0, -1
while lo <= hi:
    steps = steps + 1
    mid = (lo + hi) // 2
    if a[mid] == target:
        found = mid
        break
    elif a[mid] < target:
        lo = mid + 1
    else:
        hi = mid - 1
print("found", target, "at index", found, "in", steps, "steps")

# Try it:
#   - Sort a bigger random-ish list and watch comparisons grow ~ n^2.
#   - Search a value that is absent: found stays -1 after ~log2(n) steps.
