# Searching: linear vs binary

**Linear search** scans every element — $O(n)$. If the array is **sorted**, **binary search** checks the middle and throws away half the candidates each step — $O(\log n)$. Slide the step and watch the search interval **halve**:

```plot
{"title": "Binary search halves the interval each step", "xLabel": "index", "yLabel": "", "xRange": [-1, 16], "yRange": [-1, 1.6], "controls": [{"name": "step", "range": [0, 4], "value": 0, "step": 1, "label": "step"}], "series": [{"points": [[0, 0], [15, 0]], "color": "#cbd5e1", "label": "sorted array 0..15"}], "vectors": [{"fromExpr": ["8-8/2^step", "0.6"], "xExpr": "8+8/2^step", "yExpr": "0.6", "color": "#16a34a", "label": "candidates left"}]}
```

16 elements take at most 4 comparisons ($\log_2 16$); a million take only 20. Here is the candidate count, linear vs binary:

```plot
{"title": "Candidates remaining per step", "xLabel": "steps", "yLabel": "candidates", "xRange": [0, 16], "yRange": [0, 16], "functions": [{"expr": "16-x", "label": "linear: −1 each step", "color": "#dc2626"}, {"expr": "16/2^x", "label": "binary: ÷2 each step", "color": "#16a34a"}]}
```

**MATLAB**
```matlab
lo = 1; hi = numel(a);
while lo <= hi
    mid = floor((lo + hi) / 2);
    if a(mid) == target, break; elseif a(mid) < target, lo = mid + 1; else, hi = mid - 1; end
end
```

**Python**
```python
lo, hi = 0, len(a) - 1
while lo <= hi:
    mid = (lo + hi) // 2
    if a[mid] == target: break
    elif a[mid] < target: lo = mid + 1
    else: hi = mid - 1
```

**Next:** putting elements in order — sorting.