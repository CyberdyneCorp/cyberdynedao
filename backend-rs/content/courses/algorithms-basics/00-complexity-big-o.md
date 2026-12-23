# Complexity & Big-O

An algorithm's **time complexity** says how its work grows with the input size $n$ — independent of the machine. **Big-O** keeps only the dominant term: $O(1)$, $O(\log n)$, $O(n)$, $O(n\log n)$, $O(n^2)$, $O(2^n)$. For small $n$ they're close; as $n$ grows they diverge brutally — choosing the green curve over the red one is what algorithm design is about:

```plot
{"title": "Big-O: how work grows with input size n", "xLabel": "n", "yLabel": "operations", "xRange": [1, 8], "yRange": [0, 260], "functions": [{"expr": "x", "label": "O(n) linear", "color": "#16a34a"}, {"expr": "x*log2(x+1)", "label": "O(n log n)", "color": "#0891b2"}, {"expr": "x^2", "label": "O(n²) quadratic", "color": "#2563eb"}, {"expr": "2^x", "label": "O(2ⁿ) exponential", "color": "#dc2626"}]}
```

We care about the **worst case** (the guarantee) and usually ignore constants. Time it in practice with `tic/toc` (MATLAB) or `time.perf_counter()` (Python), but reason about it with Big-O.

**Next:** the first big win — binary search.