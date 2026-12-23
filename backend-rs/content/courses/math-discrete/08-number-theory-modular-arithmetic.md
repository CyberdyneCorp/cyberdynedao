# Number theory & modular arithmetic

Whole numbers, primes and remainders power cryptography, hashing and error
detection.

## Modular arithmetic — clock math

$a \bmod m$ is the remainder after dividing by $m$; it **wraps around** like a
clock. Slide the modulus and watch the sawtooth — this wraparound is hash
buckets, ring buffers, cyclic indices and checksums:

```plot
{"title": "x mod m wraps around (clock arithmetic)", "xLabel": "x", "yLabel": "x mod m", "xRange": [0, 24], "yRange": [0, 12], "controls": [{"name": "m", "range": [2, 12], "value": 5, "step": 1, "label": "modulus m"}], "functions": [{"expr": "mod(x, m)", "label": "x mod m", "color": "#2563eb"}]}
```

## Primes, GCD and RSA

- **Primes** are the atoms of multiplication (Fundamental Theorem of Arithmetic).
- **Euclid's algorithm** finds $\gcd(a,b)$ astonishingly fast.
- **Modular exponentiation** ($a^e \bmod m$, computed without ever building the
  giant $a^e$) underlies **RSA**: easy to multiply two big primes, brutally hard
  to factor the product back — the asymmetry that secures the web.

Error-detecting codes (ISBN, credit-card Luhn, CRC) are modular arithmetic too.

**Next:** implement these in code.
