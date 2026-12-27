# Rightsmith

A Mac app that finds your installed apps and puts the ones you choose in Finder's right-click menu.

## Features

- Finds the apps on your Mac and suggests the ones worth having in the menu, with a reason for each.
- Shows a live preview of the menu for empty space, folders and files.
- Can show an app only for the files it says it can open.
- Lets you rename and reorder items, or group them in one submenu.
- Adds **New File**, **Copy Path** and **Copy Name**.

## Install

Needs a Mac with Apple silicon and macOS 13 or later. So far it has only been tested on macOS 27.

1. Download the zip from [Releases](https://github.com/tajbinkhan/rightsmith/releases/latest) and unzip it.
2. Move **Rightsmith** to your Applications folder.
3. Open it. macOS will block it the first time, because the app isn't notarized by Apple. Go to **System Settings → Privacy & Security**, scroll down, and click **Open Anyway**.
4. In Rightsmith, click **Turn on** if it says Finder isn't showing your menu yet.

If you'd rather not run an app Apple hasn't checked, build it yourself with the steps below.

## How it works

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

Run the Rust tests with `cargo test` in `src-tauri/`.

## Limits

- The app isn't notarized, which needs a paid Apple Developer account. That is why macOS blocks it the first time.
- The Finder extension can read your files, to pass their location to other apps. It only writes when you choose **New File**, and nothing is sent anywhere.
- Finder may hide extension items in folders managed by iCloud Drive or other sync apps.
- Terminals are only ever given folders, because they would run some files as scripts.
- Kitty, Alacritty, WezTerm, Hyper and Tabby aren't suggested: they ignore the folder they're asked to open.

## Licence

[MIT](LICENSE)
