<p align="center">
  <img src="docs/screenshots/logo.png" width="96" alt="Mirlum" />
</p>

<h1 align="center">Mirlum</h1>

<p align="center">
  Минималистичный браузер для Linux, Windows и Android со встроенной блокировкой рекламы и трекеров.
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong> · <a href="README.uk.md">Українська</a>
</p>

---

Лёгкий браузер без аккаунтов, облачной синхронизации и лишних надстроек. Десктоп — Tauri + WebKitGTK/WebView2 + Svelte 5, Android — Kotlin + Jetpack Compose + GeckoView.

- Встроенная блокировка (списки `adblock` + `custom.txt` на ПК, защита от трекеров GeckoView на Android)
- Папки вкладок, панель закладок, настраиваемая верхняя панель и импорт/экспорт закладок HTML на ПК
- Полноэкранный поиск, миниатюры вкладок со свайпом для закрытия, инкогнито и выгрузка неактивных вкладок на Android
- Три темы (`Тёмная`, `Светлая`, `Кармин`) и три языка (`EN`, `RU`, `UK`)

## Скриншоты

### Десктоп

![Mirlum Desktop — главная](docs/screenshots/desktop-start.png)

### Android

|                            Главная                             |                            Вкладки                             |                              Настройки                               |
| :------------------------------------------------------------: | :------------------------------------------------------------: | :------------------------------------------------------------------: |
| ![Mirlum Android — главная](docs/screenshots/android-home.png) | ![Mirlum Android — вкладки](docs/screenshots/android-tabs.png) | ![Mirlum Android — настройки](docs/screenshots/android-settings.png) |

## Установка

Готовые архивы для Linux, zip-сборки для Windows и APK для Android (`arm64-v8a`) собираются автоматически в GitHub Actions на каждом теге `v*` и публикуются в [GitHub Releases](https://github.com/pzwt4cc/mirlum/releases).

### Arch Linux — из исходников (`PKGBUILD`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si
```

### Arch Linux — готовый бинарник (`PKGBUILD-bin`)

```bash
git clone https://github.com/pzwt4cc/mirlum.git
cd mirlum/packaging/arch
makepkg -si -p PKGBUILD-bin
```

> **Примечание:** после публикации тега на GitHub обновите `sha256sums` командой `updpkgsums`.

### Windows

Скачайте `mirlum-<version>-windows-x86_64.zip` со страницы [Releases](https://github.com/pzwt4cc/mirlum/releases), распакуйте и запустите `mirlum.exe` (требуется WebView2 Runtime, обычно предустановлен в Windows 10/11).

### Android

Скачайте `mirlum-<version>-android-arm64.apk` со страницы [Releases](https://github.com/pzwt4cc/mirlum/releases) и установите.

### Ручная сборка

#### Десктоп (Linux)

Зависимости: `webkit2gtk-4.1`, `gtk3`, `libsoup3`, `glib2`, `cairo`, `gdk-pixbuf2`, `openssl`, `rust`/`cargo`, `nodejs`, `npm`, `pkgconf`.

```bash
npm --prefix desktop/ui ci
npm --prefix desktop/ui run build
cargo build --release --locked --manifest-path desktop/src-tauri/Cargo.toml
./desktop/src-tauri/target/release/mirlum
```

#### Android

Нужны JDK 21 и Android SDK (`compileSdk 35`).

```bash
./android/gradlew -p android assembleRelease
```

Готовый APK: `android/app/build/outputs/apk/release/app-release.apk`.

## Лицензия

[MIT](LICENSE)
