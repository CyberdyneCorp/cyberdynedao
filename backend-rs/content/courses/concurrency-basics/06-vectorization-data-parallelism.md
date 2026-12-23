# The fastest 'parallelism' in Python often isn't threads at all — it's
# VECTORIZATION. numpy applies one operation across a whole array at once (SIMD /
# parallel hardware under the hood, with the GIL released). Compare a scalar loop
# to a vectorized op. Press Run.

import numpy as np

# Scalar / sequential: a Python loop processes one element at a time.
small = np.arange(1, 11)            # 1..10
loop_total = 0
for x in small:
    loop_total = loop_total + int(x) * int(x)
print("loop sum of squares (1..10):", loop_total)

# Data-parallel: ONE vectorized expression over the whole array.
n = 1_000_000
big = np.arange(1, n + 1)
vec_total = int((big * big).sum())            # squared & summed in one parallel op
print("vectorized sum of squares (1..%d): %d" % (n, vec_total))
print("closed-form n(n+1)(2n+1)/6:        %d" % (n * (n + 1) * (2 * n + 1) // 6))

# Vectorization is 'data parallelism': the SAME operation applied to MANY elements
# simultaneously. A matmul is the same idea at higher dimension:
A = np.ones((100, 100))
B = np.ones((100, 100))
C = A @ B                                      # 100x100x100 multiply-adds, parallel
print("matmul (100x100) element [0,0] =", float(C[0, 0]))
print("for numerical work, vectorize first — it beats Python threads every time")
