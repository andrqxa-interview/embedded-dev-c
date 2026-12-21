# Embedded Dev Rust

Курс підготовки до роботи **Embedded-інженером** для слухачів **без досвіду програмування**.
Мова курсу — **Rust**: він компілюється в машинний код так само, як C, працює на мікроконтролерах без
операційної системи, але більшість помилок пам'яті і гонок даних ловить ще під час компіляції.
C у курсі теж є — у межах, потрібних, щоб читати чужий код і викликати його з Rust (FFI).

## Співпраця з компанією-партнером

Курс створено **разом з компанією-партнером**, яка готова **працевлаштувати випускників** і
**фінансово підтримує слухачів ще під час навчання**. Тому програма побудована навколо
мінімальних вимог партнера до трьох ролей, на які він набирає людей:

| Вимога партнера | Support Engineer | Automation Engineer | Software Engineer | Де в курсі |
|---|---|---|---|---|
| Linux | обов'язково | обов'язково | обов'язково | [тема 1, урок 2](tema-1-rust/02_linux_i_terminal.md), [тема 5, урок 1](tema-5-merezhi-instrumenty/01_linux_pohlybleno.md) |
| Switching & Routing | обов'язково | обов'язково | обов'язково | [тема 5, уроки 2–5](tema-5-merezhi-instrumenty/02_merezhi_osnovy.md) |
| Embedded Systems | обов'язково | обов'язково | обов'язково | [тема 3](tema-3-embedded/README.md), [тема 4](tema-4-miltech/README.md), [реальний дрон](proekty/realnyi-dron/README.md) |
| tcpdump / Wireshark | обов'язково | обов'язково | обов'язково | [тема 5, уроки 6–7](tema-5-merezhi-instrumenty/06_tcpdump_wireshark.md) |
| Ticketing / Bug Tracking | обов'язково | обов'язково | обов'язково | [тема 5, урок 8](tema-5-merezhi-instrumenty/08_bag_trekinh.md), [тема 1, урок 12](tema-1-rust/12_git.md) |
| Debugging / Troubleshooting | обов'язково | обов'язково | обов'язково | [тема 1, урок 11](tema-1-rust/11_pomylky_i_vidlagodzhennya.md) (`rust-gdb`, паніки, `Result`), [тема 3](tema-3-embedded/README.md) (`probe-rs`, `defmt`, логічний аналізатор, мультиметр), розділи «Типові помилки» |
| CI/CD | обов'язково | обов'язково | — | [тема 5, урок 10](tema-5-merezhi-instrumenty/10_ci_cd.md) |
| Python | — | обов'язково | — | **не входить у курс** (див. нижче) |
| Test Automation | — | обов'язково | — | [тема 5, урок 9](tema-5-merezhi-instrumenty/09_modulni_testy.md) (`cargo test`), [тема 4, урок 9](tema-4-miltech/09_testuvannya_bezpeka.md) (автотести в SITL) |
| C | — | — | обов'язково | курс на **Rust**; C — читання коду і FFI ([тема 1, урок 19](tema-1-rust/19_unsafe_ffi_makrosy.md)), проєкти |
| Technical English (Intermediate+) | обов'язково | обов'язково | обов'язково | модуль 2 плану (англійська) + [тема 5, урок 11](tema-5-merezhi-instrumenty/11_tekhnichna_anhliyska.md) |

**Найкраще курс готує до ролі Support Engineer** — її вимоги закрито повністю. Для **Software Engineer**
партнер вимагає C: курс дає Rust і C на рівні читання та FFI, тож мову варто узгодити з партнером.
Для **Automation Engineer** бракує Python: за рішенням організаторів його в курсі немає.

> **Технічна англійська.** Модуль 2 навчального плану доводить англійську до B1, а партнер вимагає
> Intermediate+ (B1+/B2). Урок 11 теми 5 дає практичний мінімум інженера, але мовної підготовки не
> замінює — рекомендуємо підняти цільовий рівень модуля 2.

## Програма

| № | Тема | Аудиторія, год | Самостійно, год | Всього |
|---|---|---|---|---|
| 1 | [Основи програмування на Rust (з нуля)](tema-1-rust/README.md) | 79 | 114 | 193 |
| 2 | [Алгоритми, структури даних і математика](tema-2-algorytmy/README.md) | 36 | 54 | 90 |
| 3 | [Embedded-розробка на мікроконтролерах (STM32, embassy)](tema-3-embedded/README.md) | 44 | 66 | 110 |
| 4 | [MilTech системи: автопілот, дрони, симуляція (MAVLink на Rust)](tema-4-miltech/README.md) | 33 | 56 | 89 |
| | **Модуль 3 навчального плану** | **192** | **290** | **482** |
| 5 | [Мережі та інструменти інженера](tema-5-merezhi-instrumenty/README.md) — під вимоги партнера | 44 | 60 | 104 |
| | [Проєкт «Реальний дрон + Raspberry Pi»](proekty/realnyi-dron/README.md) | 8 | 10 | 18 |
| | **Разом** | **244** | **360** | **604** |

**Логіка курсу:**

- **Тема 1 — «мова».** Rust з нуля і цілком: типи, `match`, `Option`/`Result`, зрізи і рядки, структури
  й модулі, власність і позичання, Git, Cargo, трейти, ітератори, потоки, `async`, `unsafe`, FFI, `no_std`.
  Усі приклади — про датчики й дрони.
- **Тема 2 — «мислення».** Алгоритми рівно в обсязі embedded-розробника: кільцевий буфер, хеш-таблиця,
  пошук шляху, фільтри, координати, біти і CRC — на масивах фіксованого розміру, без купи там, де її
  уникають у прошивках.
- **Тема 3 — «залізо».** STM32 Nucleo-F446RE і фреймворк **embassy**: GPIO, таймери, ШІМ, АЦП,
  переривання, регістри через PAC, UART/I2C/SPI, власні драйвери датчиків на `embedded-hal`,
  асинхронні задачі, watchdog. Прошивка і логи — `probe-rs` і `defmt`. Міні-проєкт — телеметрійний модуль.
- **Тема 4 — «система».** Дрон з відкритим автопілотом ArduPilot: спершу в симуляторі SITL, потім на
  реальному дроні. Зв'язок з автопілотом — крейт **`mavlink`** і `std::net`.
- **Тема 5 — «робоче місце інженера».** Linux, мережі, Wireshark, баг-трекінг, модульні тести, CI/CD,
  технічна англійська — те, що партнер перевіряє на відборі.

## Проєкти

| Проєкт | Коли | Залізо |
|---|---|---|
| [Телеметрійний модуль](tema-3-embedded/14_mini_proekt_telemetriya.md) | кінець теми 3 | Nucleo + датчики |
| [Підсумковий проєкт: обліт заборонених зон](proekty/pidsumkovyi-proekt/README.md) | кінець теми 4 | не потрібне, лише симулятор |
| [Реальний дрон + Raspberry Pi](proekty/realnyi-dron/README.md) | після теми 4 | навчальний дрон, Raspberry Pi 5 |
| [Пульт оператора](proekty/pult-operatora/README.md) (додатковий) | після тем 3–4 | Nucleo, кнопки, дисплей |

> Проєкти поки що на C: їх переписування на Rust ще попереду.

## Як навчатися

1. Іди по темах і уроках по порядку. Кожен урок: «Що вивчимо» → теорія → **«Запусти приклад»** з блоком
   «Що маєш побачити» → типові помилки → вправи → «Перевір себе».
2. Код уроку лежить у `code/lessonNN/`: `example.rs` — приклад з уроку, `exercises.rs` — вправи з `TODO`.
   Більші уроки — Cargo-проєкти з `Cargo.toml`.
3. Вправи **перевіряють себе самі**: запусти — і побачиш `[OK]` або `[FAIL]` для кожного завдання.

```bash
git clone https://github.com/Vovchick4/embedded-dev-cpp.git embedded-dev-c
cd embedded-dev-c/tema-1-rust/code/lesson04
rustc --edition 2024 exercises.rs && ./exercises
```

## Що потрібно

| | Windows | macOS | Linux |
|---|---|---|---|
| Компілятор і термінал | WSL Ubuntu (`wsl --install -d Ubuntu`), далі як у Linux | `xcode-select --install`, потім `rustup` | `sudo apt install build-essential gdb git curl`, потім `rustup` (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh`) |
| Редактор | VS Code (+ розширення WSL, rust-analyzer, CodeLLDB) | VS Code | VS Code |
| Тема 3 | `rustup target add thumbv7em-none-eabihf`, `probe-rs` (у Windows — нативно, не в WSL) | те саме | те саме + правила udev для ST-LINK |
| Тема 4 | ArduPilot SITL у WSL + Mission Planner; крейт `mavlink` Cargo завантажує сам | ArduPilot SITL + QGroundControl | ArduPilot SITL + QGroundControl |
| Тема 5 | tcpdump, Wireshark (у Windows), iproute2 у WSL | tcpdump, Wireshark; мережеві лаби — лише в Linux/WSL | tcpdump, Wireshark, iproute2 |

Покрокове встановлення: [тема 1, урок 2](tema-1-rust/02_linux_i_terminal.md),
[тема 3](tema-3-embedded/README.md), [тема 4, урок 2](tema-4-miltech/02_ardupilot_sitl_gcs.md).
Курс перевірено на Rust 1.100, редакція 2024.

> **Windows:** клонуй репозиторій **всередину** WSL (`cd ~ && git clone ...`), а не в `/mnt/c/...`.

## Обладнання

- **На слухача (тема 3):** STM32 Nucleo-F446RE, макетна плата, перемички, резистори, світлодіоди, кнопки,
  потенціометр, сервопривід SG90, USB-UART CP2102, MPU-6050, BMP280, QMC5883L, GPS NEO-M8N, дисплей SSD1306.
- **На групу:** стенд ESC + мотор + LiPo (без пропелера), логічні аналізатори, мультиметри, паяльні станції.
- **Навчальний дрон:** рама Holybro X500 V2 + Pixhawk 6C з ArduPilot + GPS M10 з компасом + SiK-телеметрія +
  пульт ELRS + 4S LiPo, бортовий комп'ютер **Raspberry Pi 5** — деталі й обґрунтування в
  [проєкті «Реальний дрон»](proekty/realnyi-dron/README.md).

Повний список з кількостями — у [посібнику викладача](dlya-vykladacha/README.md).

## Контроль знань

- Після кожної теми — практичне завдання з автоматичною перевіркою (вправи `[OK]`/`[FAIL]`, `cargo test`) і короткий усний захист.
- Після теми 3 — міні-проєкт «телеметрійний модуль» на реальній платі.
- Підсумковий проєкт: автономна місія в симуляторі, демонстрація в Mission Planner / QGroundControl і пояснення архітектури.
- Співбесіда-симуляція за вимогами партнера до обраної ролі, частина — англійською.

## Структура репозиторію

```
├── tema-1-rust/                  19 уроків: Rust з нуля
├── tema-2-algorytmy/             10 уроків: алгоритми на Rust
├── tema-3-embedded/              14 уроків: STM32 + embassy, прошивки Cargo + вправи на ПК
├── tema-4-miltech/               10 уроків: ArduPilot, MAVLink на Rust, Lua, скрипти SITL
├── tema-5-merezhi-instrumenty/   11 уроків: Linux, мережі, Wireshark, баг-трекінг, тести, CI/CD, англійська
├── proekty/                      проєкти (поки на C)
│   ├── pidsumkovyi-proekt/       автономна місія в обхід заборонених зон
│   ├── realnyi-dron/             навчальний дрон + Raspberry Pi: журнал і вартовий
│   └── pult-operatora/           залізний пульт на STM32 керує дроном у SITL
├── dlya-vykladacha/              посібник викладача, розв'язки (тримати приватно!), інструменти
├── docs/                         сайт курсу (GitHub Pages), генерує scripts/site/build_site.py
└── scripts/check_all.sh          перевірка всього курсу (її ж запускає GitHub Actions)
```
