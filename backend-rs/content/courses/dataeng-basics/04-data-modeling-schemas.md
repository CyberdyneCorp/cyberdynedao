# Data modeling & schemas

**Data modeling** is designing how data is structured for its purpose. The right
model makes queries fast and intuitive; the wrong one makes everything painful.
The key insight: **transactional** and **analytical** systems want **opposite**
models.

**Normalized (OLTP)** — your app's database. Data is split into many tables with
**no redundancy** (3rd normal form): a customer's address lives in one place, and
orders reference it by id. **Great for writes** (update once, no anomalies) but
analytical queries need many **joins**.

**Dimensional / denormalized (OLAP)** — the warehouse. Optimised for **reads and
aggregation**, accepting redundancy for speed and simplicity. The standard is the
**star schema**:

```
            dim_date
                |
 dim_user --- FACT_orders --- dim_product
                |
           dim_country
```

- **Fact table** — the **measurements/events** at the centre: one row per business
  event (an order), with **numeric measures** (amount, quantity) and **foreign
  keys** to dimensions. Long and narrow; this is where the rows pile up.
- **Dimension tables** — the **descriptive context** you slice/filter by: who
  (user), what (product), when (date), where (country). Short and wide.

Analysts then "slice and dice": *revenue (fact measure) by product category and
month (dimensions)* — a simple star join. (A **snowflake schema** further
normalises dimensions; usually the star's simplicity wins.)

Two more modeling realities:

- **Slowly Changing Dimensions (SCD)** — dimension attributes change (a user moves
  country). **Type 1** overwrites (lose history); **Type 2** adds a new row with
  validity dates (**keep history**) — vital for correct "as-of" reporting.
- **Grain** — define exactly **what one fact row represents** ("one row per order
  line") before anything else; a fuzzy grain corrupts every aggregate built on it.

Model with the **consumer** in mind: normalize for transactional integrity,
**dimensionalise for analytics**. Picking the grain and the star schema well is
what makes a warehouse fast and a joy to query.
