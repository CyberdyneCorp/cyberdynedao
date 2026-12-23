# Matrices by hand in pure Python (lists of lists). In real work you'd use NumPy
# (A @ B, np.linalg.solve) or MATLAB (A*B, A\b) — see the lessons — but building
# the 2x2 case by hand shows exactly what those one-liners compute.

A = [[2.0, 1.0], [1.0, 3.0]]
B = [[1.0, 0.0], [4.0, 1.0]]

# MATRIX MULTIPLY  C = A * B   (each entry = a row of A dotted with a column of B)
c00 = A[0][0] * B[0][0] + A[0][1] * B[1][0]
c01 = A[0][0] * B[0][1] + A[0][1] * B[1][1]
c10 = A[1][0] * B[0][0] + A[1][1] * B[1][0]
c11 = A[1][0] * B[0][1] + A[1][1] * B[1][1]
print("A * B =", [[c00, c01], [c10, c11]])

# TRANSPOSE (swap rows and columns)
print("A^T   =", [[A[0][0], A[1][0]], [A[0][1], A[1][1]]])

# DETERMINANT of the 2x2
det = A[0][0] * A[1][1] - A[0][1] * A[1][0]
print("det(A) =", det)

# SOLVE  A x = b  using the inverse formula (valid because det != 0)
b0 = 5.0
b1 = 10.0
x0 = (A[1][1] * b0 - A[0][1] * b1) / det
x1 = (-A[1][0] * b0 + A[0][0] * b1) / det
print("solve A x = [5, 10]  ->  x =", round(x0, 4), round(x1, 4))
print("check  A x =", round(A[0][0] * x0 + A[0][1] * x1, 4), round(A[1][0] * x0 + A[1][1] * x1, 4))

# Try it:
#   - Swap A and B in the multiply: in general A*B is NOT equal to B*A.
#   - Make A singular (rows [1,2] and [2,4]): det = 0, so there is no unique solution.
