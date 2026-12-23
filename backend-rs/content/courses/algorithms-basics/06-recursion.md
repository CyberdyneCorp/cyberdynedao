# Recursion

A **recursive** function solves a problem by calling itself on a smaller piece, stopping at a **base case**. Factorial: $n! = n\cdot(n-1)!$, with $0! = 1$. Each call adds a frame to the **call stack**.

```python
def factorial(n):
    if n <= 1: return 1          # base case
    return n * factorial(n - 1)  # recursive case
```

But naive recursion can explode. `fib(n) = fib(n-1) + fib(n-2)` re-computes the same calls again and again — its call tree branches exponentially:

```plot
{"title": "Recursion tree of fib(3) — each call branches into two", "equal": true, "grid": false, "xRange": [-0.39999999999999997, 3.7], "yRange": [-0.7, 2.7], "series": [{"points": [[2, 2], [1, 1]], "color": "#cbd5e1"}, {"points": [[2, 2], [3, 1]], "color": "#cbd5e1"}, {"points": [[1, 1], [0.3, 0]], "color": "#cbd5e1"}, {"points": [[1, 1], [1.7, 0]], "color": "#cbd5e1"}], "points": [{"x": 2, "y": 2, "label": "f3", "color": "#2563eb", "size": 10}, {"x": 1, "y": 1, "label": "f2", "color": "#2563eb", "size": 10}, {"x": 3, "y": 1, "label": "f1a", "color": "#2563eb", "size": 10}, {"x": 0.3, "y": 0, "label": "f1b", "color": "#2563eb", "size": 10}, {"x": 1.7, "y": 0, "label": "f0", "color": "#2563eb", "size": 10}, {"xExpr": "if(t<1,2,if(t<2,1,if(t<3,0.3,if(t<4,1.7,3))))", "yExpr": "if(t<1,2,if(t<2,1,if(t<3,0,if(t<4,0,1))))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 5], "label": "call order"}}
```

That's $O(2^n)$ calls; **memoizing** (caching results) collapses it to $O(n)$ — the gateway to dynamic programming in the Advanced course:

```plot
{"title": "Naive recursion explodes; memoization is linear", "xLabel": "n", "yLabel": "calls", "xRange": [1, 14], "yRange": [0, 1000], "functions": [{"expr": "2^x", "label": "naive fib ~O(2ⁿ)", "color": "#dc2626"}, {"expr": "x", "label": "memoized O(n)", "color": "#16a34a"}]}
```

Any recursion can be rewritten **iteratively** with an explicit stack — which is exactly how the labs do it.

**Next:** test what you've learned.