<div align="center">

<img src="assets/idle_1.png" alt="Rusty Bear Logo" width="140" />

# Rusty Bear 

**A lightweight, interactive desktop pet for Windows — built in pure Rust.**

![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows)
![Language](https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust)
![Release](https://img.shields.io/badge/release-v1.0.0-brightgreen?style=flat-square)
![Portable](https://img.shields.io/badge/portable-Single%20.exe-blue?style=flat-square)

</div>

---

## ✨ Features

- **Standalone Portable App:** Single `Rusty_Bear.exe` with all sprite assets and icons embedded inside — no installation or extra folders required.
- **Interactive Animations:**
  - **Idle:** Relaxes on your taskbar.
  - **Walking:** Roams smoothly across the screen and bounces off edges with auto-flipped sprites.
  - **Picked Up & Gravity:** Drag the bear anywhere on your screen and watch it fall back down with smooth gravity.
  - **Typing Detection:** Reacts while you type on your keyboard.
  - **Auto-Sleep:** Automatically falls asleep after 5 minutes of inactivity.
- **System Tray Control:** Runs cleanly in the background with no console window and hidden from the Taskbar / `Alt+Tab`. Right-click the tray icon to switch states or quit.
- **Launch on Startup:** Toggle auto-start with Windows directly from the tray menu (no Admin rights required).

---

## 🖼️ States & Preview

<div align="center">

| Idle | Walking | Picked Up | Typing | Sleeping |
| :---: | :---: | :---: | :---: | :---: |
| <img src="assets/idle_1.png" width="85" /> | <img src="assets/walk_1.png" width="85" /> | <img src="assets/picked_up_1.png" width="85" /> | <img src="assets/typing_1.png" width="85" /> | <img src="assets/sleep_1.png" width="85" /> |

</div>

---

## 🚀 How to Run

1. Go to the **[Releases](../../releases)** page.
2. Download **`Rusty_Bear.exe`**.
3. Double-click to run — that's it!

> **Tip:** Right-click the bear icon in the **System Tray** (near the clock) to switch animations, enable **Launch on Startup**, or **Quit**.

---

## 🛠️ Build from Source

```bash
git clone https://github.com/mohamedSalama-5/rusty-bear.git
cd rusty-bear
cargo build --release
```

The standalone executable will be generated at: `target/release/Rusty_Bear.exe`.

---

## 📄 License

This project is open source and available under the MIT License.