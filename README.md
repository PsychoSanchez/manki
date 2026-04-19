# Manki

A desktop flashcard app for learning German vocabulary with spaced repetition. Combines native macOS dictionary lookups with Wiktionary translations to give you rich word definitions — then schedules your reviews automatically so you study the right words at the right time.

Built with Tauri 2, Svelte 5, and Rust.

---

## Features

**Word lookup**
- Type any German word and get an instant definition from your macOS system dictionary
- English translations fetched automatically from Wiktionary
- Part of speech, definitions, synonyms, and example collocations
- Words auto-save after 3 seconds — no manual save needed

**Spaced repetition review**
- Flashcard review with exponential scheduling (intervals double on each success, up to 30 days)
- 3D card flip animation
- Keyboard-first: `Space`/`Enter` to flip, `1`/`←` to mark forgotten, `2`/`→` to mark remembered
- Configurable difficult-word frequency — inject extra hard cards to reinforce weak spots
- Block words you never want to see again

**History**
- All saved words in reverse-chronological order
- Click any word for a full definition modal

**Settings**
- Toggle card flip animations
- Toggle spaced repetition scheduling (review all words, or only words that are due)
- Adjust the difficult-word frequency (1–5 scale)

---

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop framework | Tauri 2 |
| Frontend | Svelte 5 (runes), TypeScript |
| Styling | Tailwind CSS v4 |
| Backend | Rust |
| Database | SQLite (rusqlite, bundled) |
| Dictionary | macOS DictionaryServices (native FFI) + Wiktionary REST API |
| HTTP | reqwest (async) |
| Build | Vite 6 |

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Node.js](https://nodejs.org/) (v18+)
- macOS (required for DictionaryServices integration)
- Tauri CLI: `cargo install tauri-cli`

### Development

```bash
npm install
npm run tauri dev
```

### Build

```bash
npm run tauri build
```

The app bundle will be in `src-tauri/target/release/bundle/`.

---

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `Space` / `Enter` | Flip card |
| `1` / `←` | Mark as forgotten |
| `2` / `→` | Mark as remembered |

---

## Design

480×700px window · dark warm theme · muted gold accent (`#c8a84b`) · Cormorant Garamond + DM Mono + Lora typefaces
