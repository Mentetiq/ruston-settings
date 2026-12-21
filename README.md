# Ruston Settings

Системные настройки для **RustonOS** — целиком на **Rust**: ядро
`ruston-settings-core`, интерфейс на Leptos 0.8 (CSR, WebAssembly) и нативное
окно на Tauri 2. Без Node.js и npm: только `Cargo` и `wasm-pack`.

![Ruston Settings — внешний вид](docs/screenshot.png)

![Ruston Settings — приложения](docs/screenshot-apps.png)

![Ruston Settings — язык и регион](docs/screenshot-language.png)

Встроенный в окно RustonOS (iframe) Settings и приложение Clock на Rust/WASM:

![Ruston Settings и Clock в RustonOS](docs/screenshot-rustonos.png)

## Что уже есть

- **Внешний вид** — тема (тёмная / светлая / авто), акцент (Закат / Рассвет / Сирень), обои: 3 пресета или **своё изображение с компьютера** (PNG/JPG/WebP/GIF до 30 МБ — становится фоном окна и подстраивает контраст панелей), живые обои, уменьшение движения, размер значков.
- **Шрифты** — системный / с засечками / моноширинный / **свой загруженный шрифт** (TTF, OTF, WOFF или WOFF2 до 25 МБ), размер шрифта 90–120 %, межбуквенное расстояние, образец текста.
- **Язык и регион** — язык системы (11 языков RustonOS; интерфейс Settings переведён на русский и английский), страна и город из того же списка, что использует Clock, с предпросмотром местного времени и смещения UTC. Выбор сразу пишется в общий ключ `rustonos.clock.settings.v1`.
- **Интерфейс** — эффект стекла (размытие и полупрозрачность панелей), компактный режим.
- **Рабочий стол** — количество рабочих столов (1–6), ярлыки на столе, двойной клик по заголовку окна, запоминание открытых окон, анимация окон.
- **Панель задач** — 4 пресета (Ruston, Windows, Компактная, Боковая), положение панели (сверху, снизу, слева, справа), толщина 32–64 px, иконка «Пуск» (краб, шестерёнка, звезда, сетка), стеклянный фон и граница, содержимое панели (кнопка «Пуск», поиск) и **трей на панели задач**: сеть, звук, батарея, быстрые настройки, уведомления. **Приложения** — отдельный док (на любой из четырёх сторон, с выравниванием по краю/центру/другому краю — можно поставить с другой стороны от панели задач), прямо на панели задач или скрыть значки. **Часы** — в трее или отдельным виджетом в любой точке экрана (9 якорных позиций + режим «Свободно» с перетаскиванием мышью и сохранением координат), дата, секунды, размер 12–48 px, стеклянная плашка. Любая ручная правка переводит раскладку в режим «Свои настройки».
- **Экран** — яркость, ночной свет и его интенсивность.
- **Звук** — общая громкость, mute, звуковые сигналы интерфейса и их громкость.
- **Приложения** — список из `catalog/apps.json` (сейчас 23 примера из прототипа): поиск и фильтры «Все / Включённые / Отключённые / Удалённые / Автозагрузка»; отключение и включение, удаление с подтверждением и галочкой «удалить данные» (приложение остаётся в «Удалённых» с кнопкой «Установить»), восстановление стандартных, автозагрузка для любого приложения, запуск свёрнутым.
- **Уведомления** — тосты, длительность 2/4/6 с, звук, «не беспокоить», счётчик непрочитанных, лимит истории.
- **Дата и время** — формат 24/12 ч, секунды, формат даты, что показывать в верхней панели, первый день недели, часовой пояс, NTP, живое превью часов.
- **Конфиденциальность** — история Clipboard, её лимит, очистка буфера при выходе.
- **О системе** — версия, ОС, архитектура, ядра CPU, хост, путь к файлу настроек.
- **Резервная копия** — экспорт/импорт `ruston-settings-backup.json`, сброс с подтверждением.

Список приложений в `catalog/apps.json` — примеры: он заменяется финальным списком, механика отключения/удаления/установки/автозагрузки остаётся той же.

## Архитектура

```
crates/settings-core/   — чистая логика без платформы: Settings + sanitize(),
                          страны/города (34/26, совпадают с Clock), часовые
                          пояса (chrono-tz), каталог приложений, переводы ru/en
crates/settings-app/    — интерфейс: Leptos 0.8 CSR → WASM (wasm-bindgen),
                          мост к Tauri IPC / localStorage / postMessage
crates/xtask/           — сборка без Node: dist → wasm-pack + статика,
                          embed → копия в RustonOS/public/settings,
                          exe → cargo build --release + копия exe в корень
src-tauri/              — нативное окно Tauri 2 (Rust): файлы настроек,
                          обои/шрифты, system info, экспорт/импорт, окно
frontend/               — статика: index.html, main.js, style.css, assets/
catalog/apps.json       — каталог приложений (примеры)
```

Интерфейс — три крейта и WASM; на GitHub язык проекта — Rust.

## Сборка

Нужны Rust 1.85+, цель `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`) и `wasm-pack` (`cargo install wasm-pack`). Node.js не нужен.

```bash
cargo test -p ruston-settings-core     # 18 тестов схемы, sanitize, регионов, каталога, панели задач
cargo run -p xtask -- dist             # WASM + статика → dist/
cargo run -p xtask -- exe              # dist + release exe → ./Ruston-Settings.exe
cargo run -p xtask -- embed            # dist + копия в ../RustonOS/public/settings
cargo run -p xtask -- all              # всё сразу
```

Готовый exe для Windows: `Ruston-Settings.exe` в корне проекта (копия
`target/release/ruston-settings.exe`). Сборка под Linux и macOS — те же
`cargo xtask` на соответствующей ОС (Linux: `libwebkit2gtk-4.1-dev`,
`libgtk-3-dev`). CI-шаблон на три ОС лежит в `.github/workflows/build.yml`.

## Связь с RustonOS и Clock

- Во встроенном режиме окно «Rustic Settings» в RustonOS открывает
  `public/settings/index.html?embed=1` как iframe; интерфейс узнаёт об этом по
  параметру `embed=1` и прячет собственную шапку окна.
- Мост на `postMessage`: `ruston-settings:ready` → оболочка шлёт
  `ruston-settings:init` (тема, акцент, живые обои, размер значков, громкость,
  яркость, язык, часовой пояс и настройки панели задач с треем), обратно идут `ruston-settings:change`; внешние
  изменения приходят как `ruston-settings:sync`. Обе стороны проверяют
  `event.source` и `event.origin` (только тот же origin) и передают явный
  `targetOrigin`.
- Часовой пояс пишется в `localStorage["rustonos.clock.settings.v1"]`
  (`{"schema":1,"zone":"Europe/Moscow"}`, `null` — системный) — тот же ключ
  читает `RustonOS/crates/clock-app`. В RustonOS дополнительно вызывается
  WASM-функция `set_clock_timezone(zone)`, поэтому уже запущенный Clock сразу
  пересчитывает будильники и время без перезагрузки.
- Язык системы передаётся в `I18nProvider` RustonOS и в Clock
  (`set_clock_locale`).
- **Settings и Clock — базовые (core) приложения RustonOS**: всегда установлены
  (их нельзя снять в мастере первого запуска), закреплены на доке (Часы — среди
  основных, Settings — последним), у Clock в Rust-каталоге `appCatalog.ts`
  стоит `core: true`, у Settings — тоже.
- Иконка приложения — серая «стеклянная» плитка с белым контуром шестерёнки,
  в одном стиле с иконкой Settings в доке RustonOS.

## Где хранятся настройки

| ОС | Путь |
|---|---|
| Windows | `%APPDATA%\Ruston\Settings\settings.json` |
| Linux / RustonOS | `~/.config/rustonos/settings.json` |
| macOS | `~/Library/Application Support/Ruston/Settings/settings.json` |

Рядом лежат `custom-wallpaper.txt` и `custom-font.txt` (data URL). В браузере
и во встроенном режиме — `localStorage` с теми же JSON-ключами.

## Безопасность

- В репозитории нет ключей, токенов и приватных данных; сборки (`Ruston-Settings.exe`, `dist/`, `target/`) в git не попадают.
- CSP окна Tauri: `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost`. `withGlobalTauri: false`.
- Rust-команды Tauri не принимают произвольных путей: запись только в каталог настроек и `Downloads/ruston-settings-backup.json`; импорт валидируется `sanitize()` в `settings-core`; обои и шрифты — только `data:`-URL с лимитами 30/25 МБ.
- `postMessage` между оболочкой и iframe проверяет `event.source` и `event.origin`.

## Лицензия

MIT — см. [LICENSE](LICENSE).
