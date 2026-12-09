<p align="center">
  <img src="assets/AppIcon.png" width="160" alt="Vigil, a grumpy pixel-art owl">
  <img src="assets/AppIconSleep.png" width="160" alt="Vigil, a grumpy pixel-art owl">
</p>

<h1 align="center">Vigil</h1>

<p align="center">
  <b>A grumpy owl that keeps watch over your Mac, so it never falls asleep on you.</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-13%2B-000000?logo=apple&logoColor=white" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/AppKit-objc2-0e0919" alt="AppKit via objc2">
  <img src="https://img.shields.io/badge/IOKit-power%20assertions-5b5d54" alt="IOKit power assertions">
  <img src="https://img.shields.io/badge/size-~1%20MB-e4dfba" alt="About 1 MB">
  <img src="https://img.shields.io/badge/webview-none-9d9c94" alt="No webview">
  <img src="https://img.shields.io/badge/license-MIT-3e3e3b" alt="MIT">
</p>

Vigil lives in your menu bar. Pick how long the Mac should stay awake (an hour, half a day, or until you say stop) and the owl opens its eyes and stands guard. When time runs out, it dozes off and your Mac is free to sleep again.

It is native AppKit driven from Rust: no webview, no Electron, no helper daemons. One small binary, about 1 MB installed, that does one thing.

## What it does

| Option | Effect |
|---|---|
| **1h – 12h** | Stays awake, then sleeps. Lid-closed time counts. |
| **∞** | Stays awake until you stop it. |
| **⏻** | Off. |
| **Launch at Login** | Starts with your Mac. |

## How it works

It holds a `PreventUserIdleDisplaySleep` power assertion through IOKit, the same mechanism `caffeinate` uses, and releases it when the time runs out or the app quits. You can see it with:

```sh
pmset -g assertions | grep Vigil
```

## Requirements

- macOS 13 or later
- [Rust](https://rustup.rs)

## Install

```sh
./bundle.sh
```

This builds a release binary, wraps it in `Vigil.app`, signs it ad hoc for this Mac, installs it to `/Applications` and opens it.

To run without installing:

```sh
cargo run
```

Launch at Login only works from the installed app.

## Project layout

```
src/main.rs    menu bar item and menu
src/panel.rs   header, buttons, timer, launch at login
src/power.rs   IOKit power assertion
Info.plist     app bundle metadata
bundle.sh      build, bundle and install
assets/        menu bar and app icons
```

<br>

<table width="100%">
  <tr>
    <td width="50%" align="center">
      <a href="https://sorcerers.app"><img src="https://sorcerers.app/icon.png" width="48" height="48" align="center" alt=""></a>
    </td>
    <td width="50%" align="center"><h3>a <a href="https://sorcerers.app">sorcerer</a> product</h3></td>
  </tr>
</table>
