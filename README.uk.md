<p align="center">
  <img src="docs/screenshots/logo.png" width="96" alt="Mirlum" />
</p>

<h1 align="center">Mirlum</h1>

<p align="center">
  Мінімалістичний браузер для Linux, Windows та Android із вбудованим блокуванням реклами й трекерів.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <strong>Українська</strong>
</p>

---

Легкий браузер без акаунтів, хмарної синхронізації та зайвих надбудов. Десктоп — Tauri + WebKitGTK/WebView2 + Svelte 5, Android — Kotlin + Jetpack Compose + GeckoView.

- Вбудоване блокування (списки `adblock` + `custom.txt` на ПК, захист від трекерів GeckoView на Android)
- Теки вкладок, панель закладок, налаштовувана верхня панель та імпорт/експорт закладок HTML на ПК
- Повноекранний пошук, мініатюри вкладок зі свайпом для закриття, інкогніто та вивантаження неактивних вкладок на Android
- Три теми (`Темна`, `Світла`, `Кармін`) і три мови (`EN`, `RU`, `UK`)

## Скріншоти

### Десктоп

![Mirlum Desktop — головна](docs/screenshots/desktop-start.png)

### Android

|                            Головна                             |                            Вкладки                             |                              Налаштування                               |
| :------------------------------------------------------------: | :------------------------------------------------------------: | :---------------------------------------------------------------------: |
| ![Mirlum Android — головна](docs/screenshots/android-home.png) | ![Mirlum Android — вкладки](docs/screenshots/android-tabs.png) | ![Mirlum Android — налаштування](docs/screenshots/android-settings.png) |

## Встановлення

Готові архіви для Linux, zip-збірки для Windows та APK для Android (`arm64-v8a`) збираються автоматично в GitHub Actions на кожному тезі `v*` і публікуються в [GitHub Releases](https://github.com/pzwt4cc/mirlum/releases).

### Arch Linux — із вихідного коду (`PKGBUILD`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si
```

### Arch Linux — готовий бінарник (`PKGBUILD-bin`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si -p PKGBUILD-bin
```

> **Примітка:** після публікації тегу на GitHub оновіть `sha256sums` командою `updpkgsums`.

### Windows

Завантажте `mirlum-<version>-windows-x86_64.zip` зі сторінки [Releases](https://github.com/pzwt4cc/mirlum/releases), розпакуйте та запустіть `mirlum.exe` (потрібен WebView2 Runtime, зазвичай попередньо встановлений у Windows 10/11).

### Android

Завантажте `mirlum-<version>-android-arm64.apk` зі сторінки [Releases](https://github.com/pzwt4cc/mirlum/releases) та встановіть.

### Ручна збірка

#### Десктоп (Linux)

Залежності: `webkit2gtk-4.1`, `gtk3`, `libsoup3`, `glib2`, `cairo`, `gdk-pixbuf2`, `openssl`, `rust`/`cargo`, `nodejs`, `npm`, `pkgconf`.

```bash
npm --prefix desktop/ui ci
npm --prefix desktop/ui run build
cargo build --release --locked --manifest-path desktop/src-tauri/Cargo.toml
./desktop/src-tauri/target/release/mirlum
```

#### Android

Потрібні JDK 21 та Android SDK (`compileSdk 35`).

```bash
./android/gradlew -p android assembleRelease
```

Готовий APK: `android/app/build/outputs/apk/release/app-release.apk`.

## Ліцензія

[MIT](LICENSE)
