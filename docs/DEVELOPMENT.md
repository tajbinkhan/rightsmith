# Development

## How it fits together

- **`src-tauri/`** (Rust): scans for apps, suggests useful ones, saves the menu, turns the Finder extension on.
- **`src/`** (TypeScript): the window, with a live preview of the menu.
- **`extension/`** (Swift): the Finder extension. macOS only loads these from an app bundle, so it can't be written in Tauri.

The app saves the menu to `~/Library/Application Support/local.rightsmith/menu.json`. The extension reads that file each time you right-click, so changes show up at once and the app doesn't need to be open.

## Build

Needs Rust, Node and Apple's Command Line Tools (not Xcode).

```bash
npm install
npm run app
```

The result is `build/Rightsmith.app`. Copy it to Applications, open it, and click **Turn on**.

`npm run tauri dev` works for the window, but Finder only sees the extension in the built app.

## Test

Run `cargo test` in `src-tauri/`.
