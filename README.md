# SQLite Workbench

> **[Português](docs/i18n/README.pt-PT.md)** · **English** · **[Français](docs/i18n/README.fr.md)**

A desktop GUI application for browsing and editing SQLite databases, built with Rust and [egui](https://github.com/emilk/egui).

## Features

- **Open databases** — `.db`, `.sqlite`, `.sqlite3` files
- **Data tab** — browse, filter, sort and paginate table rows; inline edit, insert and delete records
- **Schema tab** — view the SQL CREATE statement for each table
- **Stats tab** — per-column statistics (row count, nulls, unique values, min/max/avg, top values); export to JSON
- **SQL editor** — execute arbitrary queries, keyword and table/column autocomplete, Ctrl+Enter shortcut, query history and favourites
- **CSV import** — load a CSV file directly into a new table (`;` as separator, UTF-8)
- **CSV / JSON export** — export the current view or SQL results
- **Create table** — visual dialog with column definitions and foreign key support
- **Rename / drop tables** — via right-click context menu
- **ERD view** — entity-relationship diagram showing tables and foreign keys
- **Vacuum** — compact and optimise the database file, after confirmation
- **Integrity check** — find corruption and broken foreign keys, without changing the file
- **Dark / Light theme** — switchable at runtime
- **Multilingual UI** — Portuguese and English

## Install

Download the latest version from [Releases](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases): the executable or a ZIP for Windows, or a TAR.GZ for Linux, with a `SHA256SUMS.txt` to check them. The application is portable: extract it and open `sqlite-workbench-rs`. Step by step, in Portuguese: [installation guide](docs/installation-guide.md).

The Windows executable is not digitally signed, so SmartScreen may show a warning the first time.

## Use

Open a database from **File → Load .DB**. The tasks are described in the [user manual](docs/manuals/user/) (in Portuguese).

| Shortcut | Action |
|----------|--------|
| `Ctrl+Enter` | Execute SQL query |
| `Ctrl` + `+` / `Ctrl` + `-` | Zoom in / out (not saved) |

Settings (language, theme, rows per page) are stored in `settings.json`, query history in `history.json` and favourites in `favorites.json`, in the current folder: next to the executable when you double-click it.

## Develop

Requires [Rust](https://rustup.rs/) 1.95 or later.

```bash
cargo run --release        # build and run
./scripts/verificar.sh     # what CI checks: fmt, clippy, tests, cargo deny, secrets
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [development guide](docs/manuals/development/).

## Documentation and decisions

The project documentation is in [docs/](docs/README.md), in Portuguese. Decisions are recorded in [docs/adr](docs/adr); planned work is in the [ROADMAP](ROADMAP.md) and changes in the [CHANGELOG](CHANGELOG.md).

## License

Licensed under the [European Union Public Licence v1.2](LICENSE) (EUPL-1.2).
