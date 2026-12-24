# Cozy CRM

A small desktop app for keeping track of leads, built for someone who doesn't want to learn a CRM. I made it as a personal project for a family member.

![Leads view with sample data](docs/leads.png)

## What it does

- Tracks leads by status, with search, notes, and one-click email or call
- Drafts follow-up emails and summarizes notes with Claude, OpenAI, Gemini, or a local model through LM Studio
- Shows conversion rate, recent contacts, and new leads by month
- Works without AI if you skip that step in setup

![Metrics view with sample data](docs/metrics.png)

## How it works

| Part | Built with |
|---|---|
| Desktop shell and backend | Rust, Tauri 2 |
| Database | SQLite through sqlx |
| Interface | React, TypeScript, Zustand, Tailwind CSS, Recharts |

The interface never talks to the database or an AI provider directly. It calls Rust commands, which run the queries and make the API requests.

- `src-tauri/src/lib.rs`: commands and settings
- `src-tauri/src/llm.rs`: AI providers
- `src-tauri/src/metrics.rs`: metrics queries
- `src/stores/useStore.ts`: app state

## Privacy

Leads are stored in a SQLite file on your computer. When you use an AI action, that lead's notes go to the provider you chose; follow-up drafts also include the lead's name and last contact date. With LM Studio, they stay on your machine.

The database and API key are **not encrypted** by the app. Moving the key to the system keychain is the next improvement I'd make.

## Run it

You need Node.js, Rust, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev
```

## Test it

```sh
npm test
npm run lint
npm run build
cd src-tauri && cargo test
```

Built with help from AI coding tools.
