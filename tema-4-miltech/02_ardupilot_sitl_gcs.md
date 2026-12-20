# Урок 2. ArduPilot, симулятор SITL, Mission Planner / QGroundControl

> Тема 4 · аудиторія 4 год · самостійно 6 год

## Що вивчимо

- Встановити ArduPilot SITL на Windows (WSL2), macOS і Linux.
- Встановити наземну станцію: Mission Planner (Windows) або QGroundControl (macOS, Linux).
- Запустити SITL напряму бінарником і скриптом `run_sitl.sh`, розібратися з портами 5760 / 5762.
- Вручну злетіти, політати й сісти з наземної станції.
- Режими польоту ArduCopter: STABILIZE, GUIDED, LOITER, AUTO, RTL, LAND.

## Навіщо це дрону / embedded-розробнику

Кожна команда, яка пише ПЗ для дронів, тестує його спершу в симуляторі: це безкоштовно,
безпечно і швидко. «Підніми SITL і покажи» — типове перше завдання на стажуванні.
Якщо ти вмієш запустити симулятор, підключити GCS і пояснити, що відбувається на екрані, —
ти вже говориш однією мовою з командою.

## Теорія

### Що таке ArduPilot

**ArduPilot** — великий відкритий автопілот (ліцензія GPLv3). Один код — багато «машин»:
ArduCopter (мультикоптери), ArduPlane (літаки), Rover, ArduSub. Ми працюємо з **ArduCopter**.
Код збирається системою `waf` під різні плати (`--board Pixhawk6C`, `--board sitl` тощо).
Той самий ArduCopter ти пізніше прошиєш у справжній дрон курсу (урок 8).

### Встановлення: огляд

| Крок | Windows | macOS | Linux (Ubuntu 22.04 / 24.04) |
|---|---|---|---|
| Середовище | WSL2 + Ubuntu | Terminal, Homebrew | Terminal |
| Залежності ArduPilot | `install-prereqs-ubuntu.sh` | `install-prereqs-mac.sh` | `install-prereqs-ubuntu.sh` |
| Збірка | `./waf configure --board sitl && ./waf copter` | те саме | те саме |
| Наземна станція | Mission Planner (на Windows) | QGroundControl (.dmg) | QGroundControl (AppImage) |

Збірка займає 10–30 хвилин і потребує ~5 ГБ місця. Роби це вдома заздалегідь.

### Windows: WSL2 + Ubuntu + Mission Planner

**1. Встанови WSL2** (PowerShell від імені адміністратора, потім перезавантаж ПК):

```powershell
wsl --install -d Ubuntu-24.04
```

**2. У терміналі Ubuntu** (меню Пуск → Ubuntu):

```bash
sudo apt update && sudo apt install -y git
cd ~
git clone --recurse-submodules https://github.com/ArduPilot/ardupilot.git
cd ardupilot
Tools/environment_install/install-prereqs-ubuntu.sh -y
. ~/.profile                 # підхопити нові шляхи (або закрий і відкрий термінал)
./waf configure --board sitl
./waf copter
```

`--recurse-submodules` важливий: ArduPilot складається з багатьох підмодулів.
Якщо забув — виконай `git submodule update --init --recursive`.

Наприкінці має бути `'copter' finished successfully` і файл `build/sitl/bin/arducopter`.

> Хочеш стабільну версію замість найсвіжішої? Подивись гілки `git branch -r | grep Copter`,
> перейди на найновішу (наприклад `git checkout Copter-4.6`), виконай
> `git submodule update --init --recursive` і збери знову. Для справжнього дрона (урок 8)
> бери ту саму стабільну версію, що й у SITL.

**3. Mission Planner** — встанови на Windows (не в WSL!) з ardupilot.org (розділ Mission Planner,
файл `MissionPlanner-latest.msi`). WSL2 автоматично прокидає порти: SITL у WSL слухає 5760,
а Mission Planner на Windows підключається до `127.0.0.1:5760`.

Підключення: праворуч угорі вибери **TCP** → **Connect** → Host `127.0.0.1` → Port `5760`.

### macOS: Homebrew + QGroundControl

```bash
xcode-select --install                  # компілятор і git, якщо ще немає
cd ~
git clone --recurse-submodules https://github.com/ArduPilot/ardupilot.git
cd ardupilot
Tools/environment_install/install-prereqs-mac.sh -y
source ~/.zprofile                      # або закрий і відкрий термінал
./waf configure --board sitl
./waf copter
```

**QGroundControl** — завантаж `.dmg` з qgroundcontrol.com, перетягни в Applications.
Під час першого запуску SITL або QGC macOS запитає «Дозволити вхідні мережеві з'єднання?» — натисни
**Allow (Дозволити)**. Якщо випадково заборонив: System Settings → Network → Firewall → Options.

Підключення в QGC: значок Q → **Application Settings** → **Comm Links** → **Add** →
Type `TCP`, Server Address `127.0.0.1`, Port `5760` → **OK** → вибери зв'язок → **Connect**.

### Linux (Ubuntu): те саме, що в WSL, + QGroundControl AppImage

Команди встановлення ArduPilot — точно як у розділі Windows, крок 2. Потім QGroundControl:

```bash
sudo usermod -a -G dialout $USER        # доступ до USB/serial-портів (для справжнього заліза)
sudo apt remove -y modemmanager         # заважає USB-модемам телеметрії
sudo apt install -y libfuse2            # для AppImage (Ubuntu 24.04: libfuse2t64)
chmod +x QGroundControl*.AppImage
./QGroundControl*.AppImage
```

Після `usermod` вийди із системи й зайди знову. Зв'язок TCP 127.0.0.1:5760 — як на macOS.

### Запуск SITL напряму бінарником

Багато інструкцій використовують `sim_vehicle.py` (він запускає ще й MAVProxy). Ми запускаємо
сам автопілот — так менше «магії» і зрозуміліше, які порти відкриті:

```bash
cd ~/ardupilot
build/sitl/bin/arducopter --model quad --speedup 1 \
    --defaults Tools/autotest/default_params/copter.parm
```

| Параметр | Що означає |
|---|---|
| `--model quad` | модель фізики: квадрокоптер |
| `--speedup 1` | швидкість часу (2 — удвічі швидше; зручно для довгих тестів) |
| `--defaults ...copter.parm` | стартові параметри для SITL-коптера |
| `--home lat,lon,alt,heading` | точка старту (наприклад `50.4501,30.5234,180,0`) |
| `--wipe` | стерти збережені параметри (`eeprom.bin`) і почати з чистого аркуша |

SITL відкриває TCP-порти:

```
  SERIAL0 ─ TCP 5760 ─ Mission Planner / QGroundControl   (SITL чекає на це підключення!)
  SERIAL1 ─ TCP 5762 ─ наша програма на Rust (уроки 3–9)
  SERIAL2 ─ TCP 5763 ─ друга програма (журнал з проєкту «Реальний дрон», пульт оператора)
```

**Важливо:** після старту SITL пише `Waiting for connection` і **не запускає симуляцію**, доки до
порту 5760 хтось не підключиться. Спершу підключи GCS, потім запускай свої програми.

### Скрипт `run_sitl.sh`

Щоб не набирати довгу команду, у курсі є `code/scripts/run_sitl.sh`. Він:
- шукає ArduPilot у `ARDUPILOT_DIR` (за замовчуванням `~/ardupilot`);
- запускає SITL з окремої робочої папки `~/sitl-copter` (там зберігаються параметри, логи
  і папка `scripts/` для Lua — урок 7);
- ставить дім у Києві (`50.4501,30.5234,180,0`) і бере інші налаштування зі змінних середовища.

```bash
cd tema-4-miltech/code
./scripts/run_sitl.sh                                   # звичайний запуск
SPEEDUP=2 ./scripts/run_sitl.sh                         # удвічі швидше
WIPE=1 ./scripts/run_sitl.sh                            # скинути параметри
HOME_LOC=-35.363261,149.165230,584,353 ./scripts/run_sitl.sh   # інша точка дому
ARDUPILOT_DIR=/opt/ardupilot ./scripts/run_sitl.sh      # ArduPilot в іншій папці
```

### Режими польоту ArduCopter

| Режим | Номер (`custom_mode`) | Що робить | Потрібен GPS | Коли використовуємо |
|---|---|---|---|---|
| STABILIZE | 0 | Тримає рівень; газ і напрямок — з пульта | ні | ручний політ (у SITL без пульта не злетіти) |
| ALT_HOLD | 2 | Тримає висоту за барометром | ні | ручний політ |
| AUTO | 3 | Виконує завантажену місію | так | маршрути з GCS |
| GUIDED | 4 | Летить туди, куди скаже GCS / програма | так | **наші програми на Rust** |
| LOITER | 5 | Зависає на місці, тримає позицію за GPS | так | «стоп, чекаємо»; пілот перехоплює керування |
| RTL | 6 | Набирає висоту RTL_ALT, летить додому, сідає | так | повернення, failsafe |
| LAND | 9 | Сідає там, де зараз | ні | посадка, failsafe |

Номери знадобляться в уроці 4: автопілот повідомляє режим саме числом у полі `custom_mode`.

### Ручний політ з наземної станції

**Mission Planner** (вкладка Flight Data):
1. Дочекайся, поки в повідомленнях зникнуть `PreArm: ...` і з'явиться позиція (дрон на карті).
   Перші ~30 секунд EKF «прогрівається».
2. Вкладка **Actions** → у списку режимів вибери **Guided** → **Set Mode**.
3. **Arm/Disarm** → мотори увімкнуться (`ARMED` на HUD).
4. Протягом ~10 секунд правий клік по карті → **Takeoff** → висота `10`. Якщо не встигнеш, ArduPilot
   сам вимкне мотори (захист від забутого увімкненого дрона).
5. Правий клік по карті в іншому місці → **Fly To Here** — дрон полетить туди.
6. **Set Mode → Loiter** — зависне. **RTL** — повернеться додому і сяде. **Land** — сяде на місці.

**QGroundControl:** кнопка **Takeoff** зліва → повзунок підтвердження; клік по карті →
**Go to location**; режим — випадний список угорі (Hold = LOITER, Return = RTL, Land).

## Запусти приклад

Термінал 1 — SITL:

```bash
cd tema-4-miltech/code
./scripts/run_sitl.sh
```

**Що маєш побачити** (перші чотири рядки друкує наш скрипт; решту — ArduPilot, вони можуть
трохи відрізнятися між версіями):

```
SITL: /home/student/ardupilot/build/sitl/bin/arducopter
Робоча папка: /home/student/sitl-copter (сюди клади scripts/*.lua)
Дім: 50.4501,30.5234,180,0, speedup: 1
Підключи Mission Planner / QGC до TCP 127.0.0.1:5760, програму на Rust — до tcpout:127.0.0.1:5762
Setting SIM_SPEEDUP=1.000000
Starting sketch 'ArduCopter'
bind port 5760 for SERIAL0
SERIAL0 on TCP port 5760
Waiting for connection ....
```

Тепер підключи Mission Planner / QGC до `127.0.0.1:5760`. У терміналі з'явиться:

```
Connection on serial port 5760
bind port 5762 for SERIAL1
SERIAL1 on TCP port 5762
```

А в GCS — дрон на карті над Києвом, HUD (штучний горизонт), режим `STABILIZE`, `DISARMED`.
Виконай ручний політ за інструкцією вище.

Без зібраного ArduPilot скрипт чесно скаже, що робити:

```
Не знайдено /home/student/ardupilot/build/sitl/bin/arducopter
Збери ArduPilot (урок 2):  cd /home/student/ardupilot && ./waf configure --board sitl && ./waf copter
```

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Клонування без `--recurse-submodules` | `waf configure` падає з помилкою про відсутні модулі | `git submodule update --init --recursive` |
| Не виконав `. ~/.profile` після prereqs | `waf: command not found` або помилки Python | Закрий і відкрий термінал |
| Чекаєш, що симуляція почнеться сама | SITL «завис» на `Waiting for connection` | Підключи GCS до TCP 5760 — і все запуститься |
| Mission Planner підключається до UDP 14550 | Немає даних | Ми не використовуємо MAVProxy: вибирай **TCP 5760** |
| ARM одразу після старту | `PreArm: EKF not started`, `Need 3D Fix` | Почекай 30–60 с, поки EKF «прогріється» |
| ARM у STABILIZE без пульта | Мотори вимикаються через кілька секунд | Для польоту з GCS використовуй GUIDED |
| macOS: заборонив мережу в діалозі | GCS не підключається | Firewall → дозволь `arducopter` і QGroundControl |
| Запустив другий SITL, поки перший працює | `bind failed: Address already in use` | Закрий перший (`Ctrl+C`) або запусти другий з `-I1` (порти +10) |

## Вправи

Код: `code/lesson02/exercises.rs` (`rustc --edition 2024 exercises.rs && ./exercises`). Завдання в SITL — без коду, покажи викладачу.

| № | Що зробити | Складність |
|---|---|---|
| 1 | Встанови SITL і GCS на своєму комп'ютері, запусти `run_sitl.sh`, підключи GCS | ★ |
| 2 | Ручний політ: GUIDED → ARM → Takeoff 15 м → Fly To Here (3 точки) → LOITER → RTL | ★ |
| 3 | Запусти SITL з `HOME_LOC` свого міста (координати візьми з карти), переконайся, що дрон там | ★ |
| 4 | `valid_home` і `parse_home` — розбір рядка `--home` через `split(',')` і `parse::<f64>()`, результат — `Option<HomeLoc>` | ★★ |
| 5 | `home_arg` (через `format!`) і `sitl_tcp_port` для кількох екземплярів SITL | ★★ |
| 6 | Запусти `SPEEDUP=5`, виконай RTL з 200 м і порівняй час з `SPEEDUP=1` | ★★ |

## Перевір себе

1. Чому SITL після старту нічого не робить?
<details><summary>Відповідь</summary>Він чекає, поки хтось підключиться до SERIAL0 (TCP 5760). Підключи GCS.</details>

2. Який порт для Mission Planner, а який для програми на Rust, і чому не один?
<details><summary>Відповідь</summary>GCS — 5760 (SERIAL0), програма на Rust — 5762 (SERIAL1). Один TCP-порт обслуговує одного клієнта, тому кожному потрібен свій.</details>

3. Чим GUIDED відрізняється від AUTO?
<details><summary>Відповідь</summary>GUIDED — дрон виконує команди, що приходять зараз (від GCS або програми): «лети сюди». AUTO — дрон виконує заздалегідь завантажену місію по пунктах.</details>

4. Ти натиснув ARM і за 10 секунд мотори вимкнулися самі. Чому?
<details><summary>Відповідь</summary>ArduPilot вимикає мотори, якщо після ARM дрон не злетів (захист, параметр DISARM_DELAY). Треба одразу давати Takeoff.</details>

## Коротко

- ArduPilot SITL — справжній автопілот на ПК; збирається `./waf configure --board sitl && ./waf copter`.
- Windows — через WSL2 + Mission Planner, macOS і Linux — QGroundControl.
- SITL: SERIAL0 = TCP 5760 (GCS, на нього SITL чекає), SERIAL1 = TCP 5762 (програма на Rust).
- Режими: GUIDED (4) для програм, LOITER (5) — зависнути, RTL (6) — додому, LAND (9) — сісти.
- Перші 30–60 с ARM не пройде: EKF ще не готовий.
