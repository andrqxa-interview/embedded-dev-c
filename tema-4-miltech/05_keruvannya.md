# Урок 5. Керування: режим, ARM, зліт, політ у точку, посадка

> Тема 4 · аудиторія 4 год · самостійно 6 год

## Що вивчимо

- Перемикати режим: MAV_CMD_DO_SET_MODE (або повідомлення SET_MODE), GUIDED = 4.
- Вмикати мотори MAV_CMD_COMPONENT_ARM_DISARM і робити повтори, поки EKF «прогрівається».
- Злітати MAV_CMD_NAV_TAKEOFF і чекати висоту за телеметрією.
- Летіти в точку повідомленням SET_POSITION_TARGET_GLOBAL_INT: `type_mask` «лише позиція», frame `MAV_FRAME_GLOBAL_RELATIVE_ALT`.
- Обробляти помилки польоту: `enum FlightError`, оператор `?` і «що б не сталося — сідаємо».
- Сідати: режим LAND (9) або MAV_CMD_NAV_LAND, і чекати DISARM.

## Навіщо це дрону / embedded-розробнику

Це ядро автономного польоту: зліт, політ до точки, посадка. З цих «цеглинок» складаються
маршрути, автоматичні тести, обстеження поля. На практиці найбільше помилок не в самих командах,
а в **очікуванні**: команду прийнято, а дрон ще не там. Хто вміє правильно чекати й перевіряти —
пише програми, які не «ламаються» на справжньому дроні.

## Теорія

### Команда = COMMAND_LONG + очікування COMMAND_ACK

Майже все керування — це COMMAND_LONG з номером команди і сімома параметрами `float`.
Автопілот відповідає COMMAND_ACK (урок 4). У `src/drone.rs` це один метод:

```rust
pub fn command(&mut self, command: MavCmd, params: [f32; 7], ms: u64)
    -> Result<Option<MavResult>, LinkLost>;
// Ok(Some(MAV_RESULT_ACCEPTED)) — прийнято; Ok(None) — відповіді немає; Err(LinkLost) — обрив
```

Тип результату розповідає все сам: зовнішній `Result` — чи живий зв'язок, `Option` — чи була
відповідь, `MavResult` — яка. У C усе це було одним `int` (0, 1..4 або -1).

Усередині — цикл: надіслати → читати повідомлення (`poll`) до тайм-ауту, поки не прийде ACK
саме на цю команду → якщо не прийшов, повторити (до 3 разів, поле `confirmation` 0, 1, 2).
Повтор потрібен, бо в радіоканалі пакет може загубитися.

| Команда | Номер | Параметри | Що робить |
|---|---|---|---|
| `MAV_CMD_DO_SET_MODE` | 176 | p1 = 1 (`MAV_MODE_FLAG_CUSTOM_MODE_ENABLED`), p2 = номер режиму | змінити режим |
| `MAV_CMD_COMPONENT_ARM_DISARM` | 400 | p1 = 1 ARM / 0 DISARM | мотори |
| `MAV_CMD_NAV_TAKEOFF` | 22 | p7 = висота над домом, м | зліт (лише GUIDED) |
| `MAV_CMD_NAV_LAND` | 21 | p5, p6 = lat/lon (0 — тут) | посадка |
| `MAV_CMD_NAV_RETURN_TO_LAUNCH` | 20 | — | RTL |

**ACCEPTED означає «автопілот прийняв команду»**, а не «дрон уже злетів». Результат завжди
перевіряємо телеметрією.

### Порядок дій

```
 HEARTBEAT ─► частота телеметрії ─► позиція від EKF ─► GUIDED ─► ARM (з повторами) ─► TAKEOFF
                                                                                        │
     ◄─ чекати DISARM ◄─ LAND ◄─ чекати «долетіли» ◄─ SET_POSITION_TARGET ◄─ чекати висоту ┘
```

### Режим GUIDED

```rust
let custom = MavModeFlag::MAV_MODE_FLAG_CUSTOM_MODE_ENABLED.bits() as f32;   // 1
d.command_ok(MavCmd::MAV_CMD_DO_SET_MODE, [custom, CopterMode::Guided as u32 as f32, 0.0, 0.0, 0.0, 0.0, 0.0], 1000)?;
```

Альтернатива — окреме повідомлення SET_MODE (`MavMessage::SET_MODE(SET_MODE_DATA { custom_mode: 4, .. })`).
Воно старіше і не має ACK; ArduPilot розуміє обидва способи.
Після ACK `d.set_mode(CopterMode::Guided, 3000)` ще й чекає, поки `custom_mode` у HEARTBEAT стане 4:
так ми знаємо напевно, що режим змінився.

### ARM з повторами

Після старту SITL автопілот кілька десятків секунд відповідає на ARM відмовою (`FAILED` / `DENIED`):
не пройдені **pre-arm checks** — EKF ще не зійшовся, немає 3D-фіксу GPS тощо. Причину автопілот
пише в STATUSTEXT: `PreArm: EKF3 waiting for GPS config data`. Тому — чекаємо і повторюємо:

```rust
let mut armed = false;
for attempt in 1..=10 {
    let r = d.command(MavCmd::MAV_CMD_COMPONENT_ARM_DISARM, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1500)?;
    if r == Some(MavResult::MAV_RESULT_ACCEPTED) {
        d.spin(500)?;                   // дати HEARTBEAT показати ARMED
        armed = d.armed;
    }
    if armed {
        break;
    }
    d.spin(3000)?;                      // чекаємо, АЛЕ читаємо повідомлення!
}
```

`d.spin(3000)` замість `thread::sleep(Duration::from_secs(3))`: за ці 3 секунди прийдуть десятки
повідомлень, і їх треба
прочитати, інакше стан застаріє, а буфер сокета переповниться. Не роби нескінченний цикл: якщо за
~30 с не вийшло — щось не так (на справжньому дроні, наприклад, не відкалібровано компас).

### Зліт і очікування висоти

```rust
d.command_ok(MavCmd::MAV_CMD_NAV_TAKEOFF, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0 /* p7: висота, м */], 1500)?;
for _ in 0..40 {
    if d.rel_alt_m >= 10.0 * 0.95 {
        break;
    }
    d.spin(1000)?;
}
```

Порівнюємо з 95 % цілі: автопілот зупиняється «біля» 10 м (9.8, 9.9) — чекати рівно 10.0 можна вічно.
І завжди є **тайм-аут**. TAKEOFF треба дати одразу після ARM: якщо мотори крутяться на землі довше
`DISARM_DELAY` (10 с), ArduPilot їх вимкне сам.

### Політ у точку: SET_POSITION_TARGET_GLOBAL_INT

У GUIDED ціль задається не командою, а окремим повідомленням (у нього немає ACK — результат бачимо
з телеметрії):

```rust
use PositionTargetTypemask as M;
let type_mask = M::POSITION_TARGET_TYPEMASK_VX_IGNORE | M::POSITION_TARGET_TYPEMASK_VY_IGNORE
    | M::POSITION_TARGET_TYPEMASK_VZ_IGNORE | M::POSITION_TARGET_TYPEMASK_AX_IGNORE
    | M::POSITION_TARGET_TYPEMASK_AY_IGNORE | M::POSITION_TARGET_TYPEMASK_AZ_IGNORE
    | M::POSITION_TARGET_TYPEMASK_YAW_IGNORE | M::POSITION_TARGET_TYPEMASK_YAW_RATE_IGNORE;
d.link.send(&MavMessage::SET_POSITION_TARGET_GLOBAL_INT(SET_POSITION_TARGET_GLOBAL_INT_DATA {
    lat_int: geo::deg_to_e7(target.lat_deg),
    lon_int: geo::deg_to_e7(target.lon_deg),
    alt: 15.0,
    type_mask,
    target_system: d.link.target_sysid,
    target_component: d.link.target_compid,
    coordinate_frame: MavFrame::MAV_FRAME_GLOBAL_RELATIVE_ALT,  // висота НАД ДОМОМ
    ..Default::default()                // time_boot_ms, швидкості, прискорення, yaw — нулі
}))?;
```

**`type_mask`** — біти «ігнорувати це поле» (1 = ігнорувати). Ми хочемо лише позицію, тому ставимо
біти швидкостей (3–5), прискорень (6–8), yaw (10) і yaw_rate (11). Разом 0x0DF8 = 3576 (вправа 3).
У крейті маска — `bitflags`: `type_mask.bits()` дасть те саме число 3576.
Біт 9 («сила замість прискорення») не ставимо.

**Frame** визначає, від чого рахується висота:

| Frame | Висота | Коли |
|---|---|---|
| `MAV_FRAME_GLOBAL_RELATIVE_ALT` (3) | над домом | **наш вибір**: «15 м над точкою зльоту» |
| `MAV_FRAME_GLOBAL` (0) | над рівнем моря (AMSL) | якщо знаєш абсолютну висоту |
| `MAV_FRAME_GLOBAL_TERRAIN_ALT` (10) | над рельєфом | потрібна карта рельєфу |

Старі назви з суфіксом `_INT` (5, 6, 11) у новому MAVLink позначено застарілими: компілятор надрукує
`warning: use of deprecated`. Для `*_GLOBAL_INT`-повідомлень ArduPilot розуміє обидва варіанти однаково.

Якщо переплутати frame і передати 15 як AMSL, а дім на висоті 180 м над морем, дрон спробує знизитися
на 165 м — у землю. ArduPilot має захисти, але покладатися на них не можна.

### Точка «N метрів на північ, E на схід» і «долетіли?»

У `src/geo.rs` — функції з теми 2 (урок 8–9):

```rust
let target = geo::offset_m(home, 50.0, 30.0);       // 50 м пн, 30 м сх
let dist = geo::distance_m(pos, target);            // haversine, м
```

`d.goto(target, 15.0, 2.0, 60)` надсилає ціль і раз на секунду перевіряє відстань, поки вона не стане меншою за радіус
(2 м). Якщо хтось у GCS перемкнув режим з GUIDED (наприклад, пілот увімкнув LOITER) — функція
припиняє політ: людина завжди головніша за програму.

### Посадка

Режим LAND (9) або `MAV_CMD_NAV_LAND` — дрон сідає, а ArduPilot **сам вимикає мотори** після торкання
землі. Тому кінець польоту — це момент, коли ARMED зникло з HEARTBEAT.

### Спільні «цеглинки» `src/drone.rs`

`lesson05_takeoff_land.rs` розписує кожну команду явно. `lesson05_goto.rs` і наступні уроки
користуються готовими методами:

| Метод | Що робить |
|---|---|
| `Drone::connect(url)?` | відкрити з'єднання, дочекатися HEARTBEAT, запам'ятати sysid/compid автопілота |
| `d.request_default_streams()?` | SET_MESSAGE_INTERVAL: позиція 4 Гц, батарея і GPS 1 Гц |
| `d.wait_position(90)?` | чекати позицію від EKF |
| `d.set_mode(CopterMode::Guided, 3000)?` | режим + перевірка в HEARTBEAT |
| `d.arm(10, 3000)?` | ARM з повторами, запам'ятати дім (`d.home`) |
| `d.takeoff(15.0, 40)?` | зліт і очікування 95 % висоти |
| `d.goto(target, 15.0, 2.0, 60)?` | політ у точку (висота над домом) |
| `d.wait_disarmed(60)?` | чекати посадки й DISARM |

### Помилки польоту: `FlightError` і `?`

Кожен метод повертає `Flight` — це `Result<(), FlightError>`. `FlightError` — enum причин:
`LinkLost`, `NoHeartbeat`, `NoPosition`, `Rejected(команда, результат)`, `Timeout("чого чекали")`.
Оператор `?` (тема 1, урок 11) повертає помилку нагору, тому сценарій польоту читається
як список кроків:

```rust
fn fly(d: &mut Drone) -> Flight {
    d.set_mode(CopterMode::Guided, 3000)?;
    d.arm(10, 3000)?;
    d.takeoff(15.0, 40)?;
    d.goto(target, 15.0, 2.0, 60)
}
```

Але в повітрі «просто вийти з помилкою» не можна: дрон лишиться висіти в GUIDED. Тому
`run()` у `lesson05_goto.rs` ловить помилку польоту і **все одно сідає**:

```rust
let flight = fly(&mut d);
if let Err(e) = &flight {
    println!("Політ перервано: {e}");
}
if d.armed {
    d.set_mode(CopterMode::Land, 3000)?;
    d.wait_disarmed(60)?;
}
flight
```

`main` перетворює результат на код виходу: `finish(run())` друкує `Помилка: ...` і повертає 1.

## Запусти приклад

SITL і GCS запущені, дрон на землі в режимі STABILIZE. Дивись одночасно на карту в GCS.

```bash
cd tema-4-miltech/code
./scripts/run.sh lesson05_takeoff_land
```

**Що маєш побачити** (вивід з імітатора з `--speedup 5`, тому висота змінюється великими кроками;
у SITL кроків більше, а відмов ARM буде кілька, поки EKF не готовий):

```
=== Запускаю lesson05_takeoff_land  ===
Підключаюся до tcpout:127.0.0.1:5762 ...
Автопілот знайдено (sysid 1).
Чекаю позицію від EKF ...
Режим GUIDED.
  [автопілот] PreArm: EKF not started
ARM: відмова (FAILED), спроба 1/10
  [автопілот] Arming motors
ARM: успішно
Злітаю на 10 м ...
  висота 0.0 м
  висота 10.0 м
Висоту набрано, висимо 5 с.
LAND: режим увімкнено.
  висота 10.0 м
  висота 5.0 м
  [автопілот] Land complete
  [автопілот] Disarming motors
  висота 0.0 м
Сіли, мотори вимкнено. Готово.
```

Потім політ до точки і назад:

```bash
./scripts/run.sh lesson05_goto
```

```
=== Запускаю lesson05_goto  ===
Підключаюся до tcpout:127.0.0.1:5762 ...
Автопілот знайдено (sysid 1).
Чекаю позицію від EKF ...
Позиція готова.
  [автопілот] PreArm: EKF not started
ARM: відмова (FAILED), спроба 1/10
  [автопілот] Arming motors
ARM: успішно (спроба 2)
Злітаю на 15.0 м ...
  висота 0.0 м
  висота 12.5 м
  висота 15.0 м
Висоту 15.0 м досягнуто.
Дім:   50.4501000, 30.5234000 (AMSL 180.0 м)
Ціль:  50.4505497, 30.5238237 (відстань 58.3 м)
У MAVLink: lat 504505497, lon 305238237 (градуси * 10^7), висота 15.0 м НАД ДОМОМ
Летимо до цілі ...
  до точки 58.3 м, висота 15.0 м
  до точки 33.3 м, висота 15.0 м
  до точки 8.2 м, висота 15.0 м
  до точки 0.0 м, висота 15.0 м
Прилетіли. Висимо 5 с.
Летимо назад до дому ...
  до точки 58.3 м, висота 15.0 м
  до точки 33.3 м, висота 15.0 м
  до точки 8.2 м, висота 15.0 м
  до точки 0.0 м, висота 15.0 м
Сідаємо.
  висота 14.5 м, режим LAND
  висота 9.5 м, режим LAND
  висота 4.5 м, режим LAND
  [автопілот] Land complete
  [автопілот] Disarming motors
Мотори вимкнено (DISARM).
Сіли за 0.0 м від дому. Готово.
```

У SITL «до точки» зменшуватиметься поступово (~10 м/с при `WPNAV_SPEED = 1000`), а точність посадки
буде 0.2–1 м, не 0.0. Без SITL обидві програми завершуються з кодом 1:

```
Підключаюся до tcpout:127.0.0.1:5762 ...
Не вдалося підключитися: Connection refused (os error 111)
Помилка: автопілот не знайдено (немає HEARTBEAT). Чи запущено SITL?
```

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| ARM одразу після старту SITL, без повторів | `ARM: відмова`, програма завершилась | Чекати позицію і повторювати ARM 10 разів з паузою 3 с |
| `thread::sleep()` замість `d.spin()` під час очікування | Стан застарів, ACK «загубився», буфер переповнився | Під час будь-якого очікування читати повідомлення |
| TAKEOFF не в GUIDED | ACK `FAILED`, дрон стоїть | Спершу `d.set_mode(CopterMode::Guided, 3000)?` |
| Немає очікування після TAKEOFF | Політ у точку на висоті 1 м, «по траві» | Чекати 95 % висоти з тайм-аутом |
| `MAV_FRAME_GLOBAL` з висотою «над домом» | Дрон іде вниз до «15 м над морем» | `MAV_FRAME_GLOBAL_RELATIVE_ALT` або AMSL = дім + висота |
| `type_mask: PositionTargetTypemask::empty()` (або забутий у `..Default::default()`) | Автопілот бере і позицію, і нульові швидкості — поведінка непередбачувана | Маска «лише позиція» 0x0DF8 |
| `lat_int: target.lat_deg as i32` без × 10⁷ | 50 у полі «градуси × 10⁷» — це 0.000005°: ціль біля (0°, 0°) | `geo::deg_to_e7()` — × 10⁷ з округленням |
| Довго чекав після ARM | Мотори вимкнулися самі (~10 с без зльоту) | Між ARM і TAKEOFF — без пауз |
| `?` прямо в сценарії без «сідаємо» в кінці | Помилка — і програма вийшла, а дрон висить у GUIDED | Ловити `Err` польоту і сідати (`lesson05_goto.rs`). Пілот/GCS — завжди напоготові |

## Вправи

Файл: `code/lesson05/exercises.rs`. SITL-вправи — зміни копію `src/bin/lesson05_goto.rs` (наприклад, `src/bin/my_goto.rs`: Cargo знайде новий bin сам).

| № | Що зробити | Складність |
|---|---|---|
| 1 | `to_amsl` / `to_relative` — перетворення висот | ★ |
| 2 | `altitude_reached` — 95 % цілі, некоректна ціль | ★ |
| 3 | `position_only_mask` — зібрати `type_mask` з бітів | ★★ |
| 4 | `offset_m` — зсув точки на N м пн / E м сх | ★★ |
| 5 | `distance_m` — формула гаверсинусів | ★★ |
| 6 | `mission_time_s` — оцінка часу «зліт → політ → посадка», округлення вгору; нульова швидкість → `None` | ★★★ |
| 7 | SITL: зміни `lesson05_goto`, щоб дрон летів 100 м на захід на висоті 25 м і сідав там (не вдома) | ★★ |
| 8 | SITL: передай у SET_POSITION_TARGET frame `MAV_FRAME_GLOBAL` з висотою 15. Що зробив дрон? Що написав автопілот у Messages? Поверни правильно | ★★ |

## Перевір себе

1. TAKEOFF повернув ACCEPTED. Дрон уже на 10 м?
<details><summary>Відповідь</summary>Ні. ACCEPTED — команду прийнято. Висоту чекаємо за GLOBAL_POSITION_INT з тайм-аутом.</details>

2. Чому під час очікування не можна просто `thread::sleep(3 с)`?
<details><summary>Відповідь</summary>За цей час не обробляються повідомлення: стан (`armed`, висота) застаріває, можна пропустити COMMAND_ACK, а черга повідомлень росте. `d.spin()` і чекає, і читає.</details>

3. Що означає `type_mask = 0x0DF8`?
<details><summary>Відповідь</summary>Біти 3–8, 10, 11 = 1: ігнорувати швидкості, прискорення, yaw і yaw_rate. Біти 0–2 = 0: використати позицію. Тобто «лети в цю точку».</details>

4. Як програма дізнається, що дрон сів?
<details><summary>Відповідь</summary>ArduPilot сам вимикає мотори після посадки: біт ARMED у `base_mode` HEARTBEAT стає 0.</details>

## Коротко

- Команди — COMMAND_LONG + очікування COMMAND_ACK з повторами; ACCEPTED = «прийнято», не «виконано».
- GUIDED (DO_SET_MODE, p2 = 4) → ARM (400, p1 = 1, з повторами) → TAKEOFF (22, p7 = висота) → чекати 95 %.
- Політ у точку — SET_POSITION_TARGET_GLOBAL_INT: `type_mask` 0x0DF8, frame `GLOBAL_RELATIVE_ALT`, lat/lon × 1e7.
- Посадка — LAND (9); кінець польоту — зник біт ARMED.
- Під час очікування — `d.spin()`, не `sleep()`; кожне очікування — з тайм-аутом.
- Помилки — `FlightError` і `?`, але в повітрі спершу сісти, потім вийти з кодом 1.
