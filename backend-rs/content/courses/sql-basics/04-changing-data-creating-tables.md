# Changing data & creating tables

## Create a table

```sql
CREATE TABLE users (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    age  INTEGER,
    city TEXT
);
```

## Insert, update, delete

```sql
INSERT INTO users (id, name, age, city)
VALUES (1, 'Ada', 36, 'London');

UPDATE users SET age = 37 WHERE id = 1;

DELETE FROM users WHERE id = 1;
```

> **Always include a `WHERE`** on UPDATE/DELETE — without it you change *every*
> row. This is the most common beginner accident.

Constraints keep data valid: `NOT NULL`, `UNIQUE`, `PRIMARY KEY`, `DEFAULT`,
and `FOREIGN KEY` (next course) which links tables together.

**Next:** test what you've learned.
