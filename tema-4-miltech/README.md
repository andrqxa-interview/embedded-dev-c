# Тема 4. MilTech системи: автопілот, дрони, симуляція

> Аудиторія 33 год · самостійно 56 год

У цій темі ти з'єднуєш усе, що вже вмієш: C (тема 1), координати, відстані й біти (тема 2),
UART і STM32 (тема 3) — і пишеш програми, які **керують дроном у симуляторі**.
Справжній автопілот ArduPilot працює на твоєму комп'ютері (SITL), ти бачиш дрон на карті
в Mission Planner або QGroundControl, а твоя програма на C через **MAVLink C library**
читає телеметрію, злітає, облітає маршрут, стежить за батареєю й геозонами і повертає дрон додому.
Наприкінці та сама програма переїжджає на **Raspberry Pi 5 на справжньому дроні** курсу.

Тематика — **навігація, телеметрія і безпека польотів**. Жодного бойового застосування.

## Уроки

| № | Урок | Ауд | Сам |
|---|---|---|---|
| 1 | [Архітектура безпілотної системи: автопілот, наземна станція, канал зв'язку](01_arkhitektura.md) | 2 | 3 |
| 2 | [ArduPilot, симулятор SITL, Mission Planner / QGroundControl](02_ardupilot_sitl_gcs.md) | 4 | 6 |
| 3 | [MAVLink на Rust: пакет, крейт `mavlink`, TCP-клієнт](03_mavlink.md) | 3 | 5 |
| 4 | [Телеметрія: позиція, висота, батарея, режими](04_telemetriya.md) | 3 | 5 |
| 5 | [Керування: режим, ARM, зліт, політ у точку, посадка](05_keruvannya.md) | 4 | 6 |
| 6 | [Маршрути, геозони, повернення додому (RTL)](06_marshruty_geozony_rtl.md) | 4 | 7 |
| 7 | [Параметри автопілота та Lua-скрипти на борту](07_parametry_lua.md) | 3 | 5 |
| 8 | [Електроніка дрона і Raspberry Pi](08_elektronika_drona_i_raspberry_pi.md) | 3 | 4 |
| 9 | [Тестування та безпека: автотести в SITL, failsafe](09_testuvannya_bezpeka.md) | 3 | 5 |
| 10 | [Підсумковий проєкт](10_pidsumkovyi_proekt.md) | 4 | 10 |
| | **Разом** | **33** | **56** |

## Що встановити

Докладно — в [уроці 2](02_ardupilot_sitl_gcs.md) (SITL і наземна станція) і [уроці 3](03_mavlink.md) (крейт `mavlink`).

| Що | Windows | macOS | Linux |
|---|---|---|---|
| ArduPilot SITL | у WSL2 (Ubuntu) | `install-prereqs-mac.sh` | `install-prereqs-ubuntu.sh` |
| Наземна станція | Mission Planner (Windows) | QGroundControl | QGroundControl (AppImage) |
| MAVLink C library | `./scripts/get_mavlink.sh` у WSL | `./scripts/get_mavlink.sh` | `./scripts/get_mavlink.sh` |
| Компілятор, CMake, git | у WSL: `sudo apt install build-essential cmake git` | `xcode-select --install` + `brew install cmake` | `sudo apt install build-essential cmake git` |

MAVLink C library — це лише заголовні файли (`.h`): нічого не встановлюється в систему,
скрипт просто кладе їх у `code/third_party/c_library_v2`.

## Схема портів SITL — запам'ятай одразу

```
                      ArduPilot SITL (arducopter)
                    ┌─────────────────────────────┐
                    │  SERIAL0 ── TCP 5760        │◄──── Mission Planner / QGroundControl
                    │  SERIAL1 ── TCP 5762        │◄──── наша програма на C
                    │  SERIAL2 ── TCP 5763        │◄──── друга програма (журнал, пульт)
                    └─────────────────────────────┘

   C:    адреса "tcp:127.0.0.1:5762"   (на Raspberry Pi: "serial:/dev/serial0:921600")
   GCS:  TCP, адреса 127.0.0.1, порт 5760
```

Один TCP-порт — один клієнт. Тому **GCS — на 5760, програма на C — на 5762**.

## Як працювати з кодом

```
tema-4-miltech/code/
├── CMakeLists.txt          один проєкт для всіх програм (project(... C))
├── common/                 mav_link.h/.c (TCP або serial), geo.h/.c (геометрія), drone.h/.c (кроки польоту)
├── src/                    програми уроків: lesson03_connect.c ... lesson09_sitl_test.c
├── exercises/              вправи без дрона: lessonNN_exercises.c (звичайний gcc)
│   └── sitl/               заготовки вправ, які виконуються в SITL (з TODO)
├── lua/                    Lua-скрипти для борту (урок 7)
├── third_party/            сюди get_mavlink.sh кладе c_library_v2 (не комітимо)
└── scripts/
    ├── get_mavlink.sh      завантажити MAVLink C library (один раз)
    ├── run_sitl.sh         запустити SITL
    └── run.sh              зібрати й запустити програму
```

Типовий цикл роботи — **два термінали**:

```bash
# Термінал 1: симулятор (чекає на підключення GCS до порту 5760)
cd tema-4-miltech/code
./scripts/run_sitl.sh
# Далі: Mission Planner / QGroundControl -> TCP 127.0.0.1:5760

# Термінал 2: наша програма
cd tema-4-miltech/code
./scripts/run.sh lesson04_telemetry

# Вправи без дрона — будь-де, без SITL і без бібліотеки MAVLink:
cd tema-4-miltech/code/exercises
gcc -std=c11 -Wall -Wextra lesson06_exercises.c -o ex06 -lm && ./ex06
```

`run.sh` сам завантажить бібліотеку (якщо її ще немає), викличе `cmake`, збере потрібну ціль
і запустить її з твоїми аргументами. Без запущеного SITL кожна програма чесно
завершиться повідомленням «Автопілот не знайдено» і кодом виходу 1.

## Правила безпеки теми

- Польоти з програм теми — **у симуляторі**. На справжній дрон (урок 8 і проєкт
  [«Реальний дрон + Raspberry Pi»](../proekty/realnyi-dron/README.md)) код переходить лише після
  SITL, перевірок на стенді без пропелерів і з досвідченим пілотом, який тримає пульт.
- На стенді мотори крутимо **лише без пропелерів**, LiPo заряджаємо у вогнетривкому мішку.
- Будь-яка автоматика має «запасний вихід»: пілот з пультом (STABILIZE / LOITER), RTL, LAND, failsafe.
  Про це — уроки 6, 7, 8 і 9.

## Далі

- Підсумковий проєкт: [../proekty/pidsumkovyi-proekt/README.md](../proekty/pidsumkovyi-proekt/README.md)
- Реальний дрон + Raspberry Pi: [../proekty/realnyi-dron/README.md](../proekty/realnyi-dron/README.md)
- Додатковий проєкт «Пульт оператора»: [../proekty/pult-operatora/README.md](../proekty/pult-operatora/README.md)
