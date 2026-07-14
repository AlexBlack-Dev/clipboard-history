# Clipboard History

![preview](images/preview.svg)

Desktop clipboard manager built with Tauri v2 - monitor clipboard changes, search history, and restore previous entries.

## Features

- Real-time clipboard monitoring
- History of up to 200 entries
- Search/filter by content
- Click an entry to restore to clipboard
- Pin window, clear history

## Build

Requires Rust and Node.js.

```bash
npm install
npm run tauri dev    # dev mode
npm run tauri build  # production build
```

## Stack

- **Desktop shell:** Tauri v2 (Rust)
- **Frontend:** React, TypeScript, Vite
- **Clipboard:** tauri-plugin-clipboard-manager
- **Storage:** Local JSON file in app data directory

## License

MIT (c) [Alex Black](https://github.com/AlexBlack-Dev)
