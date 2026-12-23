# Aggregation & grouping

Aggregate functions collapse many rows into one value:

```sql
SELECT COUNT(*), AVG(age), MAX(age), MIN(age), SUM(age)
FROM users;
```

## GROUP BY

`GROUP BY` computes an aggregate **per group**:

```sql
SELECT city, COUNT(*) AS people, AVG(age) AS avg_age
FROM users
GROUP BY city;
```

## HAVING vs WHERE

`WHERE` filters rows **before** grouping; `HAVING` filters **groups after**:

```sql
SELECT city, COUNT(*) AS people
FROM users
WHERE age >= 18         -- filter rows first
GROUP BY city
HAVING COUNT(*) > 5;    -- keep only big cities
```

A handy mental order: `FROM → WHERE → GROUP BY → HAVING → SELECT → ORDER BY`.

**Next:** subqueries, indexes, and transactions.
