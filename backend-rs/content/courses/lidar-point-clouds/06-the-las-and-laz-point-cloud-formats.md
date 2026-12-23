# The LAS and LAZ point cloud formats

LiDAR is stored and exchanged mostly in **LAS**, an open binary format
standardized by **ASPRS** (the American Society for Photogrammetry and
Remote Sensing). **LAZ** is its losslessly compressed twin (LASzip),
typically 5-10x smaller with identical points on decompression.

A LAS file has three parts: a **public header block** (bounding box, point
count, scale and offset, CRS info), optional **variable length records
(VLRs)** that carry things like the coordinate reference system, and the
**point records** themselves.

Coordinates are stored as **integers** and reconstructed with a scale and
offset - this keeps files compact and precise:

```text
X_real = X_int * x_scale + x_offset      (same for Y and Z)

Header: x_scale = 0.01, x_offset = 500000
Stored X_int = 1234567
X_real = 1234567 * 0.01 + 500000 = 512345.67 m (e.g. UTM easting)
```

Each point record carries standard fields. The **point format** id sets
which fields exist:

```text
Common LAS point fields
-----------------------
X, Y, Z               integer coordinates (scaled as above)
Intensity             return strength
Return Number         which return of the pulse (1 = first)
Number of Returns     total returns for that pulse
Classification        ASPRS class code (see below)
GPS Time              when the pulse was fired
Red, Green, Blue      colour (point formats 2, 3, 5, 7, 8 ...)

ASPRS standard classification codes (excerpt)
0 = Created never classified   2 = Ground        5 = High vegetation
1 = Unclassified               3 = Low veg       6 = Building
9 = Water                      4 = Medium veg     7 = Low point noise
```

Newer **LAS 1.4** adds point formats 6-10 with a 16-bit classification
field (many more classes), up to 15 returns per pulse, and better support
for large files - now the default for national datasets.

```mermaid
graph TD
    LAS["LAS file"] --> HDR["Public header block"]
    LAS --> VLR["Variable length records"]
    LAS --> PTS["Point records"]
    HDR --> BBOX["Bounds scale and offset"]
    VLR --> CRS["Coordinate reference system EPSG"]
    PTS --> FIELDS["X Y Z intensity return class GPS time"]
    LAS --> LAZ["LAZ lossless compression"]
```

Remember: LAS is the ASPRS standard container, LAZ is its lossless
compression, coordinates are integers rebuilt via scale and offset, and
the **classification** field is where semantic meaning lives.
