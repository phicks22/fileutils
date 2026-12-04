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
