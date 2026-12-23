# Platforms and the market

The geospatial industry is a mix of **consumer maps**, **professional GIS
software**, **imagery providers**, and **cloud analysis platforms**.
Knowing who does what helps you place any tool you meet.

Consumer and 3D visualization:

- **Google Earth / Google Maps** - the platforms that put a browsable
  globe and Street View in front of billions of people, and popularized
  the idea of a searchable digital Earth.
- **Cesium** - open-source 3D globe and map engine for the web, built on
  the **3D Tiles** standard for streaming massive terrain and city models
  (a foundation for digital twins).

Professional GIS software:

- **ArcGIS** (Esri) - the dominant commercial GIS platform: desktop, server,
  and the ArcGIS Online cloud. Deep analysis, cartography, and enterprise
  integration.
- **QGIS** - the leading **free and open-source** desktop GIS. Feature-rich,
  extensible with Python plugins, and widely used in government and
  academia.

Imagery and data providers:

- **Planet** - operates the largest fleet of small satellites, imaging the
  entire landmass daily.
- **Maxar** - very high resolution (sub-meter) commercial imagery, often
  used for detailed mapping and defense.
- **Copernicus / Sentinel** (ESA) and **Landsat** (NASA/USGS) - free,
  open, government satellite programs.

Cloud analysis platforms:

- **Google Earth Engine** - petabytes of satellite imagery plus planetary
  scale compute, analyzed in the cloud without downloading data.
- **Microsoft Planetary Computer**, AWS, and others host open geospatial
  data next to compute.

```mermaid
graph TD
    MKT["Geospatial market"] --> CON["Consumer and 3D Google Earth Cesium"]
    MKT --> GIS["Professional GIS ArcGIS and QGIS"]
    MKT --> IMG["Imagery Planet Maxar Sentinel Landsat"]
    MKT --> CLOUD["Cloud platforms Earth Engine"]
```

A quick who-does-what table:

```text
Category        Examples                    Role
Consumer 3D     Google Earth, Cesium        browse and visualize
GIS software    ArcGIS, QGIS                analyze and map
Imagery         Planet, Maxar, Sentinel     supply the pixels
Cloud compute   Earth Engine, Planetary     analyze at scale
```

Remember: consumer maps made geospatial data mainstream; GIS software is
where analysis happens; imagery providers supply the raw pixels; and cloud
platforms increasingly bring the compute to the data.
