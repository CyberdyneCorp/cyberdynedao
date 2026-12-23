
# Scale, title blocks and drawing standards

A finished sheet carries more than geometry. The **scale** states the ratio of
drawing size to real size — $1{:}1$ full, $1{:}2$ half, $2{:}1$ enlarged. The
golden rule: **always dimension the true size**, never the scaled measurement, so
a print can be enlarged or reduced without lying about the part.

$$\text{drawn length} = \text{true length} \times \text{scale factor}.$$

```plot
{"title": "Drawn length vs true length for common scales", "xLabel": "true length (mm)", "yLabel": "drawn length (mm)", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x", "label": "1:1 full", "color": "#2563eb"}, {"expr": "0.5*x", "label": "1:2 half", "color": "#16a34a"}, {"expr": "2*x", "label": "2:1 double", "color": "#dc2626"}]}
```

The **title block** (lower-right) records part name and number, material, scale,
sheet size (A4–A0 or ANSI A–E), revision, units, tolerance defaults, and
approvals — it is the metadata index of the drawing. A **revision table** logs
every change so released prints stay traceable, and zone grid references locate
features on large sheets.

```mermaid
flowchart TB
  SHEET["Drawing sheet"] --> GEO["Views + dimensions"]
  SHEET --> TB["Title block: part no, material, scale, units"]
  SHEET --> REV["Revision table: rev, date, description"]
  SHEET --> NOTES["General notes + default tolerances"]
```

These conventions make a drawing a contract — anyone, anywhere, reads the same
intent.

**Next:** check your understanding of orthographic graphics fundamentals.
