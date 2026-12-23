# GeoJSON and client-side data

Beyond the basemap, you draw **your own data**: store locations, a
delivery route, sensor readings. On the web the lingua franca for this is
**GeoJSON** (RFC 7946) - a plain JSON format for geographic features that
every mapping library reads directly.

GeoJSON building blocks:

- A **Geometry** has a `type` and `coordinates`. Types are `Point`,
  `LineString`, `Polygon`, and their `Multi...` variants.
- A **Feature** wraps one geometry plus a free-form `properties` object
  (its attributes - name, category, value).
- A **FeatureCollection** is an array of features - the usual top-level
  object you load.

The one rule that trips people up: GeoJSON coordinates are
**[longitude, latitude]** - **X, Y**, longitude first - and always in
**WGS84 (EPSG:4326)** decimal degrees. That is the opposite order from the
`[lat, lng]` many map APIs use for a center point, so mixing them lands
your points in the wrong hemisphere.

```json
{
  "type": "FeatureCollection",
  "features": [
    {
      "type": "Feature",
      "geometry": { "type": "Point", "coordinates": [-0.09, 51.505] },
      "properties": { "name": "Central London", "kind": "office" }
    },
    {
      "type": "Feature",
      "geometry": {
        "type": "LineString",
        "coordinates": [[-0.09, 51.505], [-0.08, 51.51]]
      },
      "properties": { "name": "Short route" }
    }
  ]
}
```

Loading it is a one-liner, and you can style and bind popups from the
feature `properties`:

```javascript
// Leaflet: draw a GeoJSON FeatureCollection and label each feature
L.geoJSON(data, {
  onEachFeature: (feature, layer) =>
    layer.bindPopup(feature.properties.name)
}).addTo(map);
```

For large datasets, fetch GeoJSON over HTTP, or move to **vector tiles**
when there are too many features to send at once.

```mermaid
graph TD
    FC["FeatureCollection"] --> F["Feature"]
    F --> G["Geometry type and coordinates"]
    F --> P["Properties attributes"]
    G --> LNGLAT["Coordinates are lon lat WGS84"]
    P --> STYLE["Style and popups from properties"]
```

Remember: GeoJSON is the web's standard for features - FeatureCollection
of Features, each a geometry plus properties, with coordinates as
**[lon, lat]** in WGS84. Watch the axis order.
