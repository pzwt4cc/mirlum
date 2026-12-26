<p align="center">
  <img src="docs/screenshots/logo.png" width="96" alt="Mirlum" />
</p>

<h1 align="center">Mirlum</h1>

<p align="center">
  Minimalist browser for Linux, Windows, and Android with built-in ad and tracker blocking.
</p>

<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a>
</p>

---

Lightweight browser without accounts, sync, or clutter. Built with Tauri + WebKitGTK/WebView2 + Svelte 5 on desktop and Kotlin + Jetpack Compose + GeckoView on Android.

- Built-in blocking (`adblock` filter lists + `custom.txt` on desktop, GeckoView tracking protection on Android)
- Tab folders, bookmarks bar, customizable toolbar, and HTML bookmark import/export on desktop
- Fullscreen search, live tab thumbnails with swipe-to-close, incognito toggle, and inactive tab unloading on Android
- Three themes (`Dark`, `Light`, `Crimson`) and three languages (`EN`, `RU`, `UK`)

## Screenshots

### Desktop

![Mirlum Desktop Start Page](docs/screenshots/desktop-start.png)

### Android

|                        Start Page                         |                           Tabs                            |                             Settings                              |
| :-------------------------------------------------------: | :-------------------------------------------------------: | :---------------------------------------------------------------: |
| ![Mirlum Android Home](docs/screenshots/android-home.png) | ![Mirlum Android Tabs](docs/screenshots/android-tabs.png) | ![Mirlum Android Settings](docs/screenshots/android-settings.png) |

## Installation

Prebuilt Linux archives, Windows zip packages, and Android APKs (`arm64-v8a`) are built automatically via GitHub Actions on each `v*` tag and attached to [GitHub Releases](https://github.com/pzwt4cc/mirlum/releases).

### Arch Linux — from source (`PKGBUILD`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si
```

### Arch Linux — prebuilt binary (`PKGBUILD-bin`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si -p PKGBUILD-bin
```

> **Note:** Update `sha256sums` with `updpkgsums` after publishing a release tag on GitHub.

### Windows

Download `mirlum-<version>-windows-x86_64.zip` from [Releases](https://github.com/pzwt4cc/mirlum/releases), extract it, and run `mirlum.exe` (requires WebView2 Runtime, preinstalled on Windows 10/11).

### Android

Download `mirlum-<version>-android-arm64.apk` from [Releases](https://github.com/pzwt4cc/mirlum/releases) and install it.

### Manual build

#### Desktop (Linux)

Dependencies: `webkit2gtk-4.1`, `gtk3`, `libsoup3`, `glib2`, `cairo`, `gdk-pixbuf2`, `openssl`, `rust`/`cargo`, `nodejs`, `npm`, `pkgconf`.

```bash
npm --prefix desktop/ui ci
npm --prefix desktop/ui run build
cargo build --release --locked --manifest-path desktop/src-tauri/Cargo.toml
./desktop/src-tauri/target/release/mirlum
```

#### Android

Requires JDK 21 and the Android SDK (`compileSdk 35`).

```bash
./android/gradlew -p android assembleRelease
```

APK output: `android/app/build/outputs/apk/release/app-release.apk`.

## License

[MIT](LICENSE)
