# The fileutils CLI

## parquet (pq)

Inspect the contents of a parquet file.

```bash
fu parquet <FILE> [-v <VIEW>] [-s <START>] [-n <NROWS>] [-u <UNIQUE>] [-c <COLUMN>] [--view-columns <VIEW-COLUMNS>]
```

- **Arguments**
  - `<FILE>`: Path to a parquet file.
- **Optional arguments**
  - `-v <VIEW>`: Apply to view a slice of the table.
  - `-s <START>`: The row index at which to start the slice. Requires `<VIEW>`.
  - `-n <NROWS>`: The number of rows to view past `START`. Requires `<VIEW>`.
  - `-u <UNIQUE>`: Apply to view unique values of the table.
  - `-c <COLUMN>`: The column name from which to view unique values. Requires `<UNIQUE>`.
  - `--view-columns <VIEW-COLUMNS>`: Apply to view the columns of the file and their types.

### Examples

We have a parquet file (`example.parquet`) storing the following table:

```text
┌─────┬─────┬──────────┬───────────┐
│ a   ┆ b   ┆ c        ┆ d         │
│ --- ┆ --- ┆ ---      ┆ ---       │
│ i64 ┆ str ┆ f64      ┆ struct[1] │
╞═════╪═════╪══════════╪═══════════╡
│ 1   ┆ id1 ┆ 0.123    ┆ {1}       │
│ 2   ┆ id2 ┆ 123.343  ┆ {2}       │
│ 3   ┆ id3 ┆ 3.488    ┆ {3}       │
│ 4   ┆ id4 ┆ 0.000123 ┆ {4}       │
└─────┴─────┴──────────┴───────────┘
```

View the top slice of the table:

```bash
fu parquet example.parquet -v
```

View a slice from row 5 to row 15

```bash
fu parquet example.parquet -v -s 5 -n 10
```

View the columns of the table:

```bash
fu parquet example.parquet --view-columns
```

Once you know the columns, view the unique values of column "b":

```bash
fu parquet example.parquet -uc b
```

You can also use the `pq` alias:

```bash
fu pq example.parquet -v
```

## bson

Inspect the contents of a BSON file.

```bash
fu bson <FILE> [-e <ENTRY>] [-k <KEY>] [-n <N>]
```

- **Arguments**
  - `<FILE>`: Path to a BSON file.
- **Optional arguments**
  - `-e <ENTRY>`: View documents that have this matching value. Requires `<KEY>`.
  - `-k <KEY>`: The key corresponding to `<VALUE>`. Requires `<ENTRY>`.
  - `-n <N>`: The number of documents to view.

### Examples

We have a single BSON file (`example.bson`) that contains the following two documents:

```text
{
  "degrees": 16,
  "name": "alex",
  "trait": "wise"
},
{
  "degrees": 1,
  "name": "keenan",
  "trait": "virgo"
}
```

View all documents in the file:

```bash
fu bson example.bson
```

Print the first document:

```bash
fu bson example.bson -n 1
```

Print documents where `name` is `keenan`:

```bash
fu bson example.bson -k name -e keenan
```
