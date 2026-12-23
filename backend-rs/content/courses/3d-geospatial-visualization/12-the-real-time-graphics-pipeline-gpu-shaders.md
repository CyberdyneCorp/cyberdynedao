# The real-time graphics pipeline (GPU, shaders)

Every frame you see on a digital globe is produced by the **GPU** running the
**real-time graphics pipeline**: a fixed sequence of stages that turns 3D
geometry into 2D pixels, tens of times per second. Cesium (via **WebGL** or
**WebGPU**) drives this pipeline; understanding it demystifies performance
and appearance.

The essential stages:

1. **Vertex processing** - a **vertex shader** runs once per vertex. It
   transforms each 3D position through **model -> view -> projection**
   matrices into clip/screen space. On a globe this is where ECEF metre
   coordinates become on-screen positions.
2. **Primitive assembly and rasterization** - transformed vertices form
   triangles; rasterization figures out which **pixels (fragments)** each
   triangle covers.
3. **Fragment processing** - a **fragment (pixel) shader** runs once per
   covered pixel to compute its color: sampling textures (imagery), applying
   **PBR lighting** from the sun, fog, atmosphere.
4. **Output merging** - the **depth (z) buffer** keeps the nearest surface at
   each pixel so far things are hidden behind near ones; blending handles
   transparency. The result is written to the framebuffer and shown.

Shaders are small programs (in GLSL/WGSL) you can write. A minimal vertex
shader is just a matrix multiply:

```javascript
// GLSL vertex shader: transform a model-space position to clip space
const vertexShader = `
  attribute vec3 position;          // vertex in model space
  uniform mat4 u_modelViewProjection;
  void main() {
    // model -> view -> projection, all in one matrix here
    gl_Position = u_modelViewProjection * vec4(position, 1.0);
  }
`;
```

What this buys you as a geospatial developer:

- **Performance intuition** - too many vertices strains the vertex stage;
  overdraw and heavy lighting strain the fragment stage. Level of detail
  (fewer tiles/vertices far away) directly protects the pipeline.
- **The matrices are the coordinates** - the model-view-projection chain is
  exactly how a global ECEF position ends up as a pixel; camera moves change
  the view matrix.
- **The depth buffer and scale** - a planet spans millions of metres, so
  naive depth precision fails at global scale; engines use tricks
  (logarithmic depth) to avoid **z-fighting**.

```mermaid
graph LR
    GEO["3D geometry vertices"] --> VS["Vertex shader transform"]
    VS --> RAST["Rasterize to fragments"]
    RAST --> FS["Fragment shader shade"]
    FS --> DEPTH["Depth test and blend"]
    DEPTH --> FB["Framebuffer pixels on screen"]
    MVP["Model view projection matrices"] --> VS
```

Remember: the GPU pipeline transforms vertices, rasterizes triangles, shades
fragments, and depth-tests to pixels - every frame. Level of detail keeps
that pipeline fed with only what the view needs.
