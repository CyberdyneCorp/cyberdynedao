# Spatial Databases with PostGIS

A spatial database does not just store where things are - it lets you
**ask spatial questions in SQL**: what is within 500 metres of this
point, which parcels a river crosses, how many crimes fell inside each
precinct. **PostGIS** is the extension that turns PostgreSQL, a mature
relational database, into a full spatial engine that scales to hundreds
of millions of rows.

This course is **practical and concrete**: every lesson explains one
idea directly, shows it in a short real example - almost always a piece
of spatial SQL - and draws the idea as a diagram. After each lesson
there is a short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **Spatial databases and PostGIS** - what the extension adds and why
2. **Geometry and geography types** - the two spatial column types
3. **Spatial SQL** - measurements and relationships (ST_Distance, ST_Intersects)
4. **Spatial joins and aggregation** - combining layers by location
5. **Spatial indexing with GiST** - making spatial queries fast
6. **Query performance** - reading EXPLAIN ANALYZE and tuning
7. **Raster in the database** - storing and tiling gridded data
8. **Serving spatial data** - pg_tileserv and vector tiles

You are expected to know SQL and basic GIS ideas (coordinates, layers).
By the end you will read, write, and tune spatial queries with
confidence, and know how the data reaches a map.
