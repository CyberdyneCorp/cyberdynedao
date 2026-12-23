
# Top-down assembly and skeletons

In **bottom-up** assembly you model parts independently and mate them together.
In **top-down** assembly you start from the assembly: a **skeleton** (layout
sketch, master model, or set of reference geometry) holds the controlling
dimensions, and individual parts reference it. Change the skeleton and every part
updates — a single source of truth for shared interfaces.

Skeletons shine when many parts share an interface: a mounting pattern, an
envelope, a kinematic layout. The cost of a global change drops sharply because
edits happen once in the skeleton instead of $n$ times across $n$ parts.

```plot
{"title": "Edits to change a shared interface: bottom-up vs skeleton-driven", "xLabel": "parts sharing the interface", "yLabel": "manual edits required", "xRange": [1, 12], "yRange": [0, 12], "grid": true, "functions": [{"expr": "x", "label": "bottom-up (edit each part)", "color": "#dc2626"}, {"expr": "1", "label": "skeleton (edit once)", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  SKEL["Skeleton / master model"] --> P1["Part A references skeleton"]
  SKEL --> P2["Part B references skeleton"]
  SKEL --> P3["Part C references skeleton"]
  EDIT["Edit skeleton layout"] -->|"propagates"| P1
  EDIT --> P2
  EDIT --> P3
```

```python
# Skeleton-driven layout: parts read shared interface dimensions
skeleton = {"mount_pitch": 100.0, "envelope_h": 250.0, "shaft_axis_z": 60.0}

def bracket(skel):                      # part derives geometry from skeleton
    return {"hole_spacing": skel["mount_pitch"],
            "height":       skel["envelope_h"] - 30.0}

print(bracket(skeleton))                # {'hole_spacing': 100.0, 'height': 220.0}
skeleton["mount_pitch"] = 120.0         # one edit...
print(bracket(skeleton))                # ...updates the part
```

**Next:** the associativity that keeps drawings, parts and assemblies in sync.
