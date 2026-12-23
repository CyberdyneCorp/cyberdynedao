
# Why discretise: from continuum to elements

Most engineering fields — displacement in a loaded bracket, temperature in a fin,
pressure in a flow — are governed by **partial differential equations** that have
no closed-form solution on a real, complicated geometry. The **finite element
method (FEM)** sidesteps this by replacing the continuous body $\Omega$ with a
mesh of small, simple **elements** (lines, triangles, quads, tetrahedra) joined
at **nodes**. The unknown field is approximated by a few values *at the nodes* and
interpolated in between.

The core trade-off: more, smaller elements track the true field better but cost
more to solve. Discretisation error shrinks as the mesh is refined:

```plot
{"title": "Discretisation error vs number of elements", "xLabel": "number of elements", "yLabel": "approx. error (%)", "xRange": [1, 20], "yRange": [0, 60], "grid": true, "functions": [{"expr": "60/x^1.5", "label": "error ~ 1/n^1.5", "color": "#dc2626"}]}
```

The method is general: pick elements, choose how the field varies inside each
(the **shape functions**), enforce the governing physics in an averaged sense,
assemble, and solve a linear system $\mathbf{K}\mathbf{u}=\mathbf{F}$.

```mermaid
flowchart LR
  C["Continuous body, PDE"] --> M["Mesh: nodes + elements"]
  M --> E["Element equations"]
  E --> A["Assemble global system K u = F"]
  A --> S["Solve for nodal values"]
  S --> P["Recover stress / flux"]
```

**Next:** how the field is interpolated inside an element.
