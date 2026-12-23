# The document model

MongoDB is a **NoSQL** database that stores **documents** (JSON-like, stored as
BSON) grouped into **collections** — no fixed schema, so documents in a
collection can differ.

```json
{
  "_id": ObjectId("64a..."),
  "name": "Ada",
  "age": 36,
  "roles": ["admin", "editor"],
  "address": { "city": "London" }
}
```

| Relational | MongoDB |
|------------|---------|
| table | collection |
| row | document |
| column | field |
| JOIN | embed documents (or `$lookup`) |

Documents can **nest** objects and arrays, so related data often lives together
in one document instead of being split across tables. Every document gets a
unique `_id`.

**Next:** creating and querying documents (CRUD).
