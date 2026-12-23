# Complex numbers in pure Python (track real & imaginary parts separately),
# then draw the Mandelbrot set — defined purely by the iteration z -> z² + c.

# 1) Complex multiply:  (1 + 2i) * (3 + i)
ar = 1.0
ai = 2.0
br = 3.0
bi = 1.0
pre = ar * br - ai * bi      # real part
pim = ar * bi + ai * br      # imaginary part
print("(1+2i)*(3+i) =", pre, "+", pim, "i   (expect 1 + 7i)")

# 2) MANDELBROT: for each point c in the plane, iterate z = z² + c from 0.
#    If |z| stays bounded it's in the set (drawn as '#').
rows = 22
cols = 56
for row in range(rows):
    line = ""
    for col in range(cols):
        cr = -2.3 + 3.2 * col / cols     # real axis
        ci = -1.2 + 2.4 * row / rows     # imaginary axis
        zr = 0.0
        zi = 0.0
        it = 0
        while it < 40 and zr * zr + zi * zi <= 4.0:
            nzr = zr * zr - zi * zi + cr  # z = z² + c
            zi = 2.0 * zr * zi + ci
            zr = nzr
            it = it + 1
        if it >= 40:
            line = line + "#"            # bounded -> inside the set
        else:
            line = line + " "
    print(line)

# Try it:
#   - Zoom by narrowing the cr / ci ranges around an edge (e.g. -0.8..-0.7, 0.0..0.2).
#   - Raise the 40-iteration cap for a crisper boundary (the set's edge is a fractal).
