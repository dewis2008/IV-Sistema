# IV Sistema — Offline Sąskaitų Faktūrų Programa (macOS)

**IV Sistema** yra moderni, visiškai autonominė (*100% offline*), griežtai pagal Lietuvos Respublikos teisės aktus suprojektuota individualios veiklos (IV) ir mažų įmonių sąskaitų faktūrų valdymo programa, veikianti macOS sistemoje.

---

## 🏛️ Esminiai Architektūros ir Atitikties Principai

1. **Griežta 100% Offline Architektūra (Jokio Cloud ar HTTP API)**:
   - Visa duomenų bazė, šriftai ir PDF generatorius yra lokalūs.
   - Griežta CSP politika blokuoja bet kokias išorines tinklo užklausas.
2. **Tikslioji Sveikųjų Skaičių Aritmetika (Integer Math)**:
   - Piniginės sumos saugomos `i64` centais Rust pusėje ir `bigint` / decimal-string TypeScript pusėje.
   - Programa skirta ne PVM mokėtojams (individualiai veiklai pagal pažymą iki 45 000 € / 12 mėn. VMI ribos).
   - Kiekiai saugomi mikrovienetais (`quantity_micros`, $1\,000\,000 = 1$ vnt.).
   - Suapvalinimas: *half-up* iki cento kiekvienai eilutei, tada sumuojama.
3. **Nekintamumo Garantija (*Immutability Guarantee*)**:
   - Dokumento būsenos: `draft → issued`.
   - Išrašius sąskaitą (`issued`), SQLite duomenų bazės trigeriai blokuoja bet kokį `UPDATE` ar `DELETE`.
   - Klaidos taisomos išrašant susietą **kreditinę sąskaitą faktūrą** su nuosava serija ir numeriu.
4. **Atominė Numeracija (*Atomic Gapless Numbering*)**:
   - Numeris suteikiamas tik `BEGIN IMMEDIATE` transakcijoje tiesiai iš serijos registro `document_series.next_number`.
   - Nėra numerių pernaudojimo ar tarpų praleidimo klaidų atveju.
5. **Deterministinis PDF su Integruotu Šriftu**:
   - Generuojamas Rust pusėje su `genpdf`, naudojant integruotą Unicode šriftų šeimą (pilnas lietuviškų raidžių ąčęėįšųūž palaikymas).
   - Generuojama SHA-256 kanoninė maiša.
6. **Šifruotos Atsarginės Kopijos (`.ivbackup`)**:
   - Duomenų bazės snapshot'as ir PDF archyvuojami į ZIP ir užšifruojami su **Argon2id** (raktų išvedimas) + **AES-256-GCM** (autentifikuotas šifravimas).

---

## 🛠️ Technologijų Stekas

- **Desktop Framework**: Tauri 2 (macOS)
- **Backend / Core**: Rust 1.98+, `rusqlite` (SQLite su WAL režimu), `genpdf`, `argon2`, `aes-gcm`, `zip`, `sha2`, `chrono`
- **Frontend**: React 18, TypeScript, Tailwind CSS, TanStack Table, Recharts, Lucide Icons, Vite

---

## 🚀 Paleidimas ir Kūrimas

### Reikalavimai
- macOS (Apple Silicon arba Intel)
- Node.js 20+ & `pnpm`
- Rust 1.80+ (`cargo`, `rustc`)

### Komandos
```bash
# Įdiegti priklausomybes
pnpm install

# Paleisti kūrimo aplinkoje (Vite + Tauri)
pnpm tauri dev

# Paleisti frontend testus (Vitest)
pnpm test

# Paleisti backend testus (Rust unit & integration)
cargo test --manifest-path src-tauri/Cargo.toml

# Sukurti produkcijos macOS .app ir .dmg paketą
./scripts/release-dmg.sh
```

---

## ⌨️ Klaviatūros Trumpiniai

- `⌘ + N` — Nauja sąskaita faktūra
- `⌘ + 1` — Finansinė suvestinė (Dashboard)
- `⌘ + 2` — Sąskaitų faktūrų sąrašas
- `⌘ + 3` — Klientų sąrašas
- `⌘ + 4` — Finansinės ataskaitos ir mokesčių apskaita
- `⌘ + 5` — Programos nustatymai ir atsarginės kopijos
- `?` — Rodyti klaviatūros trumpinių lentelę
- `Esc` — Uždaryti bet kurį atidarytą modalą

---

## 📂 Projekto Struktūra

```
├── docs/compliance/         # LT teisės aktų ir VMI rekvizitų atitikties dokumentacija
├── src-tauri/
│   ├── migrations/          # SQLite migracijos ir nekintamumo trigeriai
│   ├── resources/fonts/     # Integruotas Unicode šriftas PDF generavimui
│   ├── src/
│   │   ├── backup/          # Argon2id + AES-256-GCM šifruotas archyvavimas ir atstatymas
│   │   ├── commands/        # Tauri 2 IPC komandų valdikliai
│   │   ├── db/              # SQLite prisijungimas, migracijos, CRUD repozitorijos
│   │   ├── domain/          # Pinigų aritmetika, žodžių generatorius, serijos, validacijos
│   │   ├── pdf/             # Genpdf generatorius su UTF-8 ir lietuviškomis raidėmis
│   │   └── lib.rs           # Tauri aplikacijos inicializacija ir būsenos valdymas
│   └── tests/               # Backend integraciniai testai
├── src/
│   ├── bindings/            # TypeScript IPC DTOs
│   ├── components/          # UI komponentai, lentelės, modalai, navigacija
│   ├── lib/                 # Money matematika, datos, validacijos, IPC klientas
│   ├── modules/             # Dashboard, Invoices, Clients, Reports, Settings moduliai
│   └── app/                 # React šaknys, kontekstai, paslaugų teikėjai
└── scripts/                 # DMG ir Release surinkimo skriptai
```
