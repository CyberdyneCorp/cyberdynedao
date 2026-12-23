# Why test? The cost of bugs

Automated tests aren't bureaucracy — they're what lets you **change code without
fear**. They give you:

- **Confidence to refactor** — green tests say "you didn't break anything".
- **Living documentation** — a test shows exactly how code is meant to be used.
- **Faster feedback** — catch a bug in seconds locally, not in a customer
  report.
- **Fewer regressions** — a bug you fix gets a test so it never returns.

The economic argument is stark: **the later a bug is found, the more it costs**
to fix — roughly exponentially. A bug caught while typing is nearly free; the
same bug in production can mean an incident, data loss, and a frantic hotfix:

```plot
{"title": "Cost to fix a bug by the stage it's caught", "xLabel": "stage (design → code → test → release → production)", "yLabel": "relative cost", "xRange": [0, 5], "yRange": [0, 110], "functions": [{"expr": "2^x", "label": "cost ≈ 2^stage", "color": "#dc2626"}]}
```

This is why testing **shifts left** — push detection as early as possible. The
goal isn't 100% bug-free software (impossible); it's a **fast, trustworthy
safety net** that catches the bugs that matter before your users do, and lets
the team move quickly *because* they're confident.
