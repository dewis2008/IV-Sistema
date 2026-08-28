# IV Sistema

**IV Sistema** is an offline macOS desktop application for creating and managing invoices. It is designed for Lithuanian individual activity and small-business workflows: sellers, clients, invoice series, payments, credit notes, financial summaries, Excel exports, PDFs, and encrypted backups are all managed locally.

The application has no cloud backend or HTTP API. The UI communicates with the local Rust core through Tauri IPC, and data is stored in a SQLite database in the application data directory.

## Features

- Create, edit, issue, and delete invoices.
- Manage seller profiles, clients, document series, and payment terms.
- Record and reverse payments; view invoice payment history.
- Create credit notes linked to issued invoices.
- Generate and save invoice PDFs with bundled fonts that support Lithuanian characters.
- View dashboard and reporting summaries, including income-recognition information.
- Export invoices and clients to formatted Excel files.
- Create password-protected `.ivbackup` backups and restore them when needed.
- Use light or dark mode and keyboard shortcuts for common navigation.

## Data integrity and security

- Amounts are handled as integer cents in the Rust core; item quantities use micro-units to avoid floating-point rounding errors.
- When an invoice is issued, SQLite triggers prevent changes to the invoice and its line items; deletion remains available.
- Invoice and credit-note numbering is allocated inside SQLite transactions and constrained by document-series rules.
- Backups are ZIP archives encrypted with a key derived using Argon2id and AES-256-GCM encryption.
- The SQLite database uses foreign-key enforcement, WAL mode, and an integrity check at application startup.

> The local database itself is not encrypted. Protect the macOS user account and device; use encrypted backups when exporting or retaining copies of application data.

## Technology

| Area | Technology |
| --- | --- |
| Desktop application | Tauri 2 |
| Frontend | React 18, TypeScript, Vite, Tailwind CSS |
| Backend core | Rust, Tauri commands |
| Database | SQLite via `rusqlite` |
| PDF generation | `genpdf` with bundled fonts |
| UI and visualisation | TanStack Table, Recharts, Lucide |
| Testing | Vitest and Cargo integration tests |

## Requirements

- macOS 12 or later
- Node.js 20 or later
- pnpm
- A current stable Rust toolchain (`cargo` and `rustc`)
- Xcode Command Line Tools

## Getting started

```bash
# Install JavaScript dependencies
pnpm install

# Start the desktop app in development mode
pnpm tauri dev
```

On first launch, IV Sistema creates its application-data directory, SQLite database, PDF directory, and applies any pending database migrations automatically.

## Development commands

```bash
# Start only the Vite frontend
pnpm dev

# Check TypeScript types
pnpm typecheck

# Run frontend tests
pnpm test

# Run Rust unit and integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build the frontend
pnpm build

# Build the Tauri desktop bundle
pnpm tauri build

# Create sample local data
pnpm seed

# Run the release validation and build script
./scripts/release-dmg.sh
```

The release script runs the Rust and frontend test suites, checks TypeScript types, and creates the macOS bundle. Generated DMG files are placed in `src-tauri/target/release/bundle/dmg/`.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `⌘ / Ctrl + N` | Create a new invoice |
| `⌘ / Ctrl + 1` | Open the dashboard |
| `⌘ / Ctrl + 2` | Open invoices |
| `⌘ / Ctrl + 3` | Open clients |
| `⌘ / Ctrl + 4` | Open reports |
| `⌘ / Ctrl + 5` | Open settings |
| `?` | Show keyboard shortcuts |
| `Esc` | Close an open dialog |

## Project structure

```text
.
├── docs/compliance/       # Lithuanian invoicing and source-register notes
├── scripts/               # Release packaging script
├── src/                   # React application
│   ├── app/               # Application shell and providers
│   ├── bindings/          # TypeScript IPC types
│   ├── components/        # Shared UI, layout, and data-table components
│   ├── lib/               # IPC client, money, tax, date, and validation helpers
│   └── modules/           # Dashboard, invoices, clients, reports, settings, sellers
└── src-tauri/             # Rust and Tauri application core
    ├── migrations/        # SQLite schema and integrity migrations
    ├── resources/fonts/   # Fonts embedded for PDF generation
    ├── src/backup/        # Encrypted backup and restore logic
    ├── src/commands/      # Tauri IPC command handlers
    ├── src/db/            # Database setup, migrations, and repositories
    ├── src/domain/        # Business rules and domain types
    ├── src/pdf/           # PDF rendering
    └── tests/             # Rust integration tests
```

## Compliance notes

The project includes implementation notes in [`docs/compliance/`](docs/compliance/). Before relying on the application for a particular accounting or tax case, review its current behaviour and confirm the applicable legal requirements with a qualified professional.
