# solana-conventions

A growing collection of small, focused Solana programs that exercise specific patterns from the Solana / Token-2022 / Anchor ecosystem. Each convention is self-contained and meant to be read top-to-bottom.

## Layout

```
conventions/        One folder per convention — each a self-contained Anchor workspace
└── hook-tally/     Token-2022 transfer hook
web/                SolidJS frontend (Vite + Tailwind v4) that catalogs the conventions
```

## Conventions

| Convention | What it teaches |
|---|---|
| [hook-tally](conventions/hook-tally/) | Token-2022 Transfer Hook — per-mint transfer counter via PDA. Exercises `ExtraAccountMetaList` resolution end-to-end. |

## Running a convention

```bash
cd conventions/<name>
cargo test --test integration   # LiteSVM in-process tests
anchor build                     # SBF binary + IDL
```

## Running the frontend

```bash
cd web
npm install
npm run dev
```
