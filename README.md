<p align="center">
  <img src="./assets/readme/hero.svg" width="100%" alt="Rightsmith: put the apps you use in Finder's right-click menu. Free and open source, for Mac.">
</p>

Rightsmith finds the apps on your Mac and suggests which ones are worth having a right-click away. Click **Add**, and they're in Finder's menu.

**[Download for Mac](https://github.com/tajbinkhan/rightsmith/releases/latest)** · Apple silicon, macOS 13 or later

<p align="center">
  <img src="./assets/readme/app.png" width="100%" alt="The Rightsmith window. Suggested apps are listed on the left, each with a reason and an Add button. On the right is a live preview of the right-click menu, with the chosen items below it.">
</p>

## In Finder

The menu changes with what you click. Terminal is there for a folder's empty space, and Preview is there for a picture.

| Right-click empty space | Right-click a picture |
| :---: | :---: |
| <img src="./assets/readme/finder-empty-space.png" width="440" alt="Finder's menu on empty space, ending with New File, Copy Path, Open in Terminal and Open with Visual Studio Code."> | <img src="./assets/readme/finder-picture.png" width="440" alt="Finder's menu on a picture, with Copy Path, Copy Name, Open with Visual Studio Code and Open with Preview."> |

## Install

1. Download the zip from [Releases](https://github.com/tajbinkhan/rightsmith/releases/latest) and unzip it.
2. Move **Rightsmith** to your Applications folder and open it.
3. macOS will block it the first time, because the app isn't notarized by Apple. Go to **System Settings → Privacy & Security**, scroll down, and click **Open Anyway**.
4. In Rightsmith, click **Turn on** if it says Finder isn't showing your menu yet.

If you'd rather not run an app Apple hasn't checked, you can [build it yourself](./docs/DEVELOPMENT.md#build).

## Make the menu yours

- **Choose where each item shows:** empty space, folders or files.
- **Keep it short:** show an app only for the files it can open.
- **Arrange it:** rename items, drag them into order, or group them in one submenu.
- **Add actions:** New File, Copy Path and Copy Name.

The preview shows the result as you go. Changes reach Finder right away, and Rightsmith doesn't need to stay open.

<p align="center">
  <img src="./assets/readme/app-files.png" width="100%" alt="Rightsmith previewing the menu for a .png file. The Actions list shows New File, Copy Path and Copy Name.">
</p>

## Good to know

- **Tested on one Mac so far,** running macOS 27.
- **Your files stay on your Mac.** The Finder extension can read files so it can pass them to other apps. It only writes when you choose New File, and nothing is sent anywhere.
- **iCloud Drive and other synced folders** may not show your items, because Finder can hide them there.
- **Terminals only open folders,** because they would run some files as scripts.
- **Kitty, Alacritty, WezTerm, Hyper and Tabby** aren't suggested, because they ignore the folder they're asked to open.

Built with Tauri, Rust and Swift. See [how it works and how to build it](./docs/DEVELOPMENT.md).

## Licence

[MIT](LICENSE)
