# Embedded Dev C

Курс підготовки до роботи **Embedded-інженером** для слухачів **без досвіду програмування**.
Мова курсу — **C**: на ній пишуть прошивки мікроконтролерів, драйвери і бортове ПЗ дронів.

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
| Debugging / Troubleshooting | обов'язково | обов'язково | обов'язково | [тема 1, урок 11](tema-1-rust/11_pomylky_i_vidlagodzhennya.md) (gdb, санітайзери), [тема 3](tema-3-embedded/README.md) (логічний аналізатор, мультиметр), розділи «Типові помилки» |
| CI/CD | обов'язково | обов'язково | — | [тема 5, урок 10](tema-5-merezhi-instrumenty/10_ci_cd.md) |
| Python | — | обов'язково | — | **не входить у курс** (див. нижче) |
| Test Automation | — | обов'язково | — | [тема 5, урок 9](tema-5-merezhi-instrumenty/09_modulni_testy_c.md) (Unity, CTest), [тема 4, урок 9](tema-4-miltech/09_testuvannya_bezpeka.md) (автотести в SITL) |
| C | — | — | обов'язково | **увесь курс** |
| Technical English (Intermediate+) | обов'язково | обов'язково | обов'язково | модуль 2 плану (англійська) + [тема 5, урок 11](tema-5-merezhi-instrumenty/11_tekhnichna_anhliyska.md) |

**Найкраще курс готує до ролей Software Engineer і Support Engineer** — їхні вимоги закрито повністю.
Для **Automation Engineer** бракує Python: за рішенням організаторів його в курсі немає, тож цю роль
варто обговорити з партнером (додатковий модуль Python або навчання на стажуванні).

> **Технічна англійська.** Модуль 2 навчального плану доводить англійську до B1, а партнер вимагає
> Intermediate+ (B1+/B2). Урок 11 теми 5 дає практичний мінімум інженера, але мовної підготовки не
> замінює — рекомендуємо підняти цільовий рівень модуля 2.

## Програма

| № | Тема | Аудиторія, год | Самостійно, год | Всього |
|---|---|---|---|---|
| 1 | [Основи програмування на C (з нуля)](tema-1-rust/README.md) | 54 | 77 | 131 |
| 2 | [Алгоритми, структури даних і математика](tema-2-algorytmy/README.md) | 36 | 54 | 90 |
| 3 | [Embedded-розробка на мікроконтролерах (STM32, HAL)](tema-3-embedded/README.md) | 44 | 66 | 110 |
| 4 | [MilTech системи: автопілот, дрони, симуляція (MAVLink на C)](tema-4-miltech/README.md) | 33 | 56 | 89 |
| | **Модуль 3 навчального плану** | **167** | **253** | **420** |
| 5 | [Мережі та інструменти інженера](tema-5-merezhi-instrumenty/README.md) — під вимоги партнера | 44 | 60 | 104 |
| | [Проєкт «Реальний дрон + Raspberry Pi»](proekty/realnyi-dron/README.md) | 8 | 10 | 18 |
| | **Разом** | **219** | **323** | **542** |

**Логіка курсу:**

- **Тема 1 — «мова».** C з нуля: змінні, функції, масиви і рядки, структури і модулі, вказівники і
  пам'ять, відлагодження, Git, Make і CMake. Усі приклади — про датчики й дрони.
- **Тема 2 — «мислення».** Алгоритми рівно в обсязі embedded-розробника: кільцевий буфер, хеш-таблиця,
  пошук шляху, фільтри, координати, біти і CRC — усе на C, без динамічної пам'яті там, де її уникають у прошивках.
- **Тема 3 — «залізо».** STM32 Nucleo-F446RE і офіційна бібліотека ST **HAL**: GPIO, таймери, ШІМ, АЦП,
  переривання, регістри, UART/I2C/SPI, власні драйвери датчиків, FreeRTOS, watchdog. Міні-проєкт —
  телеметрійний модуль.
- **Тема 4 — «система».** Дрон з відкритим автопілотом ArduPilot: спершу в симуляторі SITL, потім на
  реальному дроні. Зв'язок з автопілотом — **MAVLink C library** і сокети POSIX.
- **Тема 5 — «робоче місце інженера».** Linux, мережі, Wireshark, баг-трекінг, модульні тести, CI/CD,
  технічна англійська — те, що партнер перевіряє на відборі.

## Проєкти

| Проєкт | Коли | Залізо |
|---|---|---|
| [Телеметрійний модуль](tema-3-embedded/14_mini_proekt_telemetriya.md) | кінець теми 3 | Nucleo + датчики |
| [Підсумковий проєкт: обліт заборонених зон](proekty/pidsumkovyi-proekt/README.md) | кінець теми 4 | не потрібне, лише симулятор |
| [Реальний дрон + Raspberry Pi](proekty/realnyi-dron/README.md) | після теми 4 | навчальний дрон, Raspberry Pi 5 |
| [Пульт оператора](proekty/pult-operatora/README.md) (додатковий) | після тем 3–4 | Nucleo, кнопки, дисплей |

## Як навчатися

1. Іди по темах і уроках по порядку. Кожен урок: «Що вивчимо» → теорія → **«Запусти приклад»** з блоком
   «Що маєш побачити» → типові помилки → вправи → «Перевір себе».
2. Код уроку лежить у `code/lessonNN/`: `example.c` — приклад з уроку, `exercises.c` — вправи з `TODO`.
3. Вправи **перевіряють себе самі**: запусти — і побачиш `[OK]` або `[FAIL]` для кожного завдання.

```bash
git clone https://github.com/Vovchick4/embedded-dev-cpp.git embedded-dev-c
cd embedded-dev-c/tema-1-rust/code/lesson04
gcc -std=c11 -Wall -Wextra exercises.c -o exercises -lm && ./exercises
```

## Що потрібно

| | Windows | macOS | Linux |
|---|---|---|---|
| Компілятор і термінал | WSL Ubuntu (`wsl --install -d Ubuntu`), далі `sudo apt install build-essential gdb cmake git` | `xcode-select --install`, Homebrew, `brew install cmake` | `sudo apt install build-essential gdb cmake git` |
| Редактор | VS Code (+ розширення WSL, C/C++, CMake Tools) | VS Code | VS Code |
| Тема 3 | VS Code + PlatformIO (`framework = stm32cube`) | те саме | те саме |
| Тема 4 | ArduPilot SITL у WSL + Mission Planner; MAVLink C library (`scripts/get_mavlink.sh`) | ArduPilot SITL + QGroundControl | ArduPilot SITL + QGroundControl |
| Тема 5 | tcpdump, Wireshark (у Windows), iproute2 у WSL | tcpdump, Wireshark; мережеві лаби — лише в Linux/WSL | tcpdump, Wireshark, iproute2 |

Покрокове встановлення: [тема 1, урок 2](tema-1-rust/02_linux_i_terminal.md),
[тема 3, урок 3](tema-3-embedded/03_platformio.md), [тема 4, уроки 2–3](tema-4-miltech/02_ardupilot_sitl_gcs.md).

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

- Після кожної теми — практичне завдання з автоматичною перевіркою (вправи `[OK]`/`[FAIL]`, тести) і короткий усний захист.
- Після теми 3 — міні-проєкт «телеметрійний модуль» на реальній платі.
- Підсумковий проєкт: автономна місія в симуляторі, демонстрація в Mission Planner / QGroundControl і пояснення архітектури.
- Співбесіда-симуляція за вимогами партнера до обраної ролі, частина — англійською.

## Структура репозиторію

```
├── tema-1-rust/                     13 уроків: C з нуля
├── tema-2-algorytmy/             10 уроків: алгоритми на C
├── tema-3-embedded/              14 уроків: STM32 HAL, прошивки PlatformIO + вправи на ПК
├── tema-4-miltech/               10 уроків: ArduPilot, MAVLink C, Lua, скрипти SITL
├── tema-5-merezhi-instrumenty/   11 уроків: Linux, мережі, Wireshark, баг-трекінг, тести, CI/CD, англійська
├── proekty/
│   ├── pidsumkovyi-proekt/       автономна місія в обхід заборонених зон
│   ├── realnyi-dron/             навчальний дрон + Raspberry Pi: журнал і вартовий на C
│   └── pult-operatora/           залізний пульт на STM32 керує дроном у SITL
├── dlya-vykladacha/              посібник викладача, розв'язки (тримати приватно!), інструменти
└── scripts/check_all.sh          перевірка всього курсу (її ж запускає GitHub Actions)
```
