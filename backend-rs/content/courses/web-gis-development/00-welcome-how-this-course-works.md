# Web GIS Development

A **web map** is a map you pan and zoom in a browser. Behind that simple
experience sits a stack: pre-cut image or vector **tiles**, a projection
that makes tiling work (**Web Mercator**), a JavaScript **mapping
library** that stitches tiles into a smooth slippy map, data formats like
**GeoJSON**, and server-side standards from the **OGC** (WMS, WFS, WMTS)
that publish maps and features. This course walks that stack end to end.

The approach is **small and concrete**: every lesson explains one idea
directly, shows it in a short real example (a tile URL, a Leaflet
snippet, a GeoJSON fragment, a WMS request), and draws the idea as a
diagram. After each lesson there is a short quiz; at the end, a final quiz
covers the whole course.

What you will build understanding for, in order:

1. **Web mapping architecture and tiles** - why maps are cut into tiles
2. **The XYZ tiling scheme and Web Mercator** - the z/x/y grid and EPSG:3857
3. **Slippy map libraries** - Leaflet and OpenLayers
4. **Vector tiles and MapLibre GL** - data-driven, GPU-rendered maps
5. **GeoJSON and client-side data** - drawing your own features
6. **OGC web services** - WMS, WFS, WMTS interoperability standards
7. **Tile servers and styling** - producing and styling the tiles
8. **Building an interactive web map application** - assembling the whole

This is the map of the territory. By the end you will be able to read a
tile URL, choose a library, load your own data, consume an OGC service,
and reason about how a production web map fits together.
