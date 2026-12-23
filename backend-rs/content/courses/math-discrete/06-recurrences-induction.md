# Recurrences & induction

A **recurrence** defines each term from earlier ones — exactly how recursive
algorithms and dynamic programming are described.

## Induction

To prove a statement for all $n$: show it for a **base case**, then that
**$n \Rightarrow n+1$**. Like dominoes — and the formal twin of writing a loop or
a recursion that's correct for every size.

## Fibonacci grows exponentially

$F_n = F_{n-1} + F_{n-2}$. Solving the recurrence (Binet's formula) shows it grows
like $\varphi^n/\sqrt5$ with the golden ratio $\varphi \approx 1.618$ — the
points sit right on that exponential curve:

```plot
{"title": "Fibonacci grows like φⁿ (golden ratio)", "xLabel": "n", "yLabel": "Fₙ", "xRange": [1, 10], "yRange": [0, 60], "functions": [{"expr": "1.618^x/sqrt(5)", "label": "φⁿ/√5 (Binet)", "color": "#16a34a"}], "series": [{"points": [[1, 1], [2, 1], [3, 2], [4, 3], [5, 5], [6, 8], [7, 13], [8, 21], [9, 34], [10, 55]], "label": "Fibonacci", "color": "#2563eb"}]}
```

## Recurrences for algorithm cost

A divide-and-conquer algorithm's runtime is a recurrence like
$T(n) = 2\,T(n/2) + n$. The **Master theorem** reads off the answer
($T(n)=\Theta(n\log n)$ here — merge sort). Solving recurrences *is* analysing
algorithm complexity.

**Next:** number theory & modular arithmetic.
