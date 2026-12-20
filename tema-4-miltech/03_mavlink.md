# Урок 3. MAVLink на Rust: пакет, крейт `mavlink`, TCP-клієнт

> Тема 4 · аудиторія 3 год · самостійно 5 год

## Що вивчимо

- Як виглядає пакет MAVLink 2 по байтах: старт 0xFD, довжина, номер, хто надіслав, що за повідомлення, дані, CRC.
- Як рахується контрольна сума CRC-16/MCRF4XX («X.25») і навіщо CRC_EXTRA.
- Як підключити крейт **`mavlink`** до свого проєкту (Cargo, features, діалект ArduPilot).
- Повідомлення як типи: `MavMessage::HEARTBEAT(HEARTBEAT_DATA { .. })`, `write_v2_msg`, `MavlinkReader`, `match`.
- TCP-клієнт на `std::net::TcpStream`, цикл з тайм-аутом читання і власний HEARTBEAT раз на секунду.
- Спільний модуль курсу `src/link.rs`: один код для TCP (SITL) і serial (справжній дрон).

## Навіщо це дрону / embedded-розробнику

MAVLink — «спільна мова» дронів: нею говорять ArduPilot, PX4, Mission Planner, QGroundControl,
камери, підвіси, бортові комп'ютери. Крейт `mavlink` згенеровано з тих самих описів, що й
MAVLink C library всередині автопілотів, тому пакети байт у байт однакові. Якщо ти розумієш
пакет на рівні байтів і вмієш користуватися бібліотекою —
ти можеш підключити до дрона будь-що: свою наземну станцію, журнал на Raspberry Pi, пульт на STM32.

## Теорія

### Пакет MAVLink 2 по байтах

```
 ┌──────┬─────┬─────────┬────────┬─────┬───────┬────────┬─────────┬──────────┬───────┬───────────┐
 │ 0xFD │ len │ incompat│ compat │ seq │ sysid │ compid │ msgid   │ payload  │ CRC   │ підпис    │
 │ 1 Б  │ 1 Б │  1 Б    │  1 Б   │ 1 Б │ 1 Б   │ 1 Б    │ 3 Б     │ 0–255 Б  │ 2 Б   │ 13 Б (опц)│
 └──────┴─────┴─────────┴────────┴─────┴───────┴────────┴─────────┴──────────┴───────┴───────────┘
  старт  довжина  прапорці        номер  хто надіслав      що за      дані       контр.  лише якщо
         даних                    пакета                   повідомл.             сума    incompat & 1
```

| Поле | Що означає |
|---|---|
| `0xFD` | початок пакета MAVLink 2 (у старого MAVLink 1 — `0xFE` і коротший заголовок) |
| `len` | довжина payload у байтах |
| `incompat_flags` | біт 0 = пакет підписаний (наприкінці ще 13 байтів підпису). Невідомий біт — пакет відкидають |
| `compat_flags` | прапорці, які можна ігнорувати |
| `seq` | номер пакета 0..255 по колу — за пропусками видно втрати в радіоканалі |
| `sysid`, `compid` | хто надіслав: номер апарата і номер пристрою в ньому |
| `msgid` | номер повідомлення, 3 байти little-endian (0 = HEARTBEAT, 33 = GLOBAL_POSITION_INT) |
| `payload` | дані; поля впорядковані за розміром (спершу 8-, 4-, 2-байтові, потім 1-байтові), little-endian |
| `CRC` | контрольна сума, 2 байти, молодший перший |

Справжній пакет — наш HEARTBEAT, який надрукує програма цього уроку:

```
FD 09 00 00 00 F5 BE 00 00 00 | 00 00 00 00 06 08 00 04 03 | 1B 89
 │  │  │  │  │  │  │  └─msgid─┘   custom_mode  │  │  │  │  │   CRC 0x891B
 │  │  │  │  │  │  compid 190 (0xBE)          │  │  │  │  mavlink_version 3
 │  │  │  │  │  sysid 245 (0xF5)              │  │  │  system_status 4 (ACTIVE)
 │  │  │  │  seq 0                            │  │  base_mode 0
 │  │  incompat, compat                       │  autopilot 8 (INVALID: «я не автопілот»)
 │  len 9                                     type 6 (GCS)
 старт
```

Службових байтів — 12 (10 заголовок + 2 CRC). HEARTBEAT: 9 байтів даних → пакет 21 байт.

**Обрізання нулів.** MAVLink 2 не передає нулі в кінці payload: якщо останні поля дорівнюють 0,
`len` зменшується. Приймач сам «доповнює» нулями. COMMAND_ACK має 10 байтів полів, а з
нулями в кінці по дроту йдуть лише 2. Це економить радіоканал (вправа 4).

### Контрольна сума: CRC-16/MCRF4XX і CRC_EXTRA

CRC рахується від байта `len` до кінця payload (стартовий байт не входить), а потім до неї
додається ще один байт — **CRC_EXTRA**. Це «відбиток» опису повідомлення (назви й типи полів):
у HEARTBEAT він 50, у GLOBAL_POSITION_INT — 104. Сам CRC_EXTRA по дроту не передається.
Навіщо: якщо в автопілота й GCS різні версії опису повідомлення, CRC не зійдеться, і пакет
буде відкинуто, а не розібрано неправильно.

Алгоритм (у MAVLink його називають X.25; повна назва — CRC-16/MCRF4XX), початкове значення 0xFFFF:

```rust
fn crc_accumulate(b: u8, crc: u16) -> u16 {
    let mut tmp = b ^ (crc as u8);       // молодший байт crc
    tmp ^= tmp << 4;                     // u8: старші біти відкидаються самі
    let tmp = u16::from(tmp);
    (crc >> 8) ^ (tmp << 8) ^ (tmp << 3) ^ (tmp >> 4)
}
```

У C тут легко забути приведення `(uint8_t)` і отримати неправильну CRC. У Rust `tmp` має тип `u8`,
тому `tmp << 4` теж `u8`: зайві біти відкидаються. До `u16` переходимо явно, через `u16::from`.

Перевірка: CRC рядка `"123456789"` = 0x6F91. Той самий прийом, що CRC8 у темі 3, лише 16 бітів.

**Підпис (signing)** — 13 байтів наприкінці пакета з `incompat_flags = 0x01`; захищає від чужих команд
у радіоканалі. Ключ налаштовують в автопілоті й GCS; у SITL і на наших уроках підпис вимкнено.

### Найважливіші повідомлення

| Повідомлення (msgid) | Хто надсилає | Що всередині |
|---|---|---|
| **HEARTBEAT** (0) | усі, раз на секунду | тип апарата, тип автопілота, `base_mode` (біт 7 = ARMED), `custom_mode` (номер режиму: 4 = GUIDED) |
| **SYS_STATUS** (1) | автопілот | напруга батареї (мВ), струм (сА), заряд (%) |
| **GLOBAL_POSITION_INT** (33) | автопілот | `lat`, `lon` — градуси × 10⁷; `alt` — мм над морем; `relative_alt` — мм над домом |
| **COMMAND_LONG** (76) | GCS → автопілот | номер команди + 7 параметрів: 400 = ARM/DISARM, 22 = TAKEOFF, 511 = частота повідомлень |
| **COMMAND_ACK** (77) | автопілот → GCS | відповідь на команду: ACCEPTED / DENIED / FAILED / UNSUPPORTED |
| **STATUSTEXT** (253) | автопілот | текст для оператора: `PreArm: ...`, `Arming motors` |

### sysid і compid: хто є хто

| Учасник | sysid | compid |
|---|---|---|
| Автопілот ArduPilot | 1 | 1 (`MAV_COMP_ID_AUTOPILOT1`) |
| Mission Planner / QGC | 255 | 190 |
| **Наша програма-GCS** | **245** | 190 (`MAV_COMP_ID_MISSIONPLANNER`) |
| Бортовий комп'ютер (Raspberry Pi, урок 8) | 1 (як у дрона) | 191 (`MAV_COMP_ID_ONBOARD_COMPUTER`) |

Беремо 245, а не 255, щоб автопілот і ти в журналах відрізняли нашу програму від Mission Planner.
ArduPilot — MAVLink-маршрутизатор: усе, що він надсилає, бачать і GCS (порт 5760), і програма (5762),
а команди від кожного він виконує. Тому в Mission Planner видно, як дрон злітає за командою з Rust.

**Власний HEARTBEAT.** Наша програма — теж учасник мережі, тож раз на секунду надсилає свій HEARTBEAT
(тип `MAV_TYPE_GCS`). Без нього ArduPilot не знає, що GCS на зв'язку (від цього залежить failsafe
втрати GCS, урок 9), а деякі автопілоти не шлють дані «мовчазним» клієнтам.

### Крейт `mavlink`: підключення

У Rust MAVLink — це крейт [`mavlink`](https://crates.io/crates/mavlink). Його код **згенеровано**
з тих самих XML-описів повідомлень, що й MAVLink C library: кожне повідомлення — структура
`<НАЗВА>_DATA`, усі разом — один `enum MavMessage`. Крейт уміє також відкривати з'єднання:
TCP, UDP і serial-порт. У `code/Cargo.toml` він уже підключений:

```toml
[dependencies]
mavlink = { version = "0.21", default-features = false, features = ["std", "dialect-ardupilotmega", "transport-tcp", "transport-udp", "transport-direct-serial"] }
```

`features` вибирають, що компілювати. `dialect-ardupilotmega` — **діалект** ArduPilot: усі
стандартні повідомлення (`common`) плюс специфічні для ArduPilot (для PX4 вистачило б `dialect-common`).
`transport-*` — види з'єднань. Діалектів десяток, і кожен — тисячі рядків згенерованого коду:
вмикаємо лише потрібне, інакше перша збірка триватиме хвилини.

Версію фіксує `Cargo.lock` (як підмодуль git фіксував би версію C-бібліотеки). Перша збірка
завантажує крейт з crates.io, тому потрібен інтернет; далі все береться з кешу Cargo.

```bash
cd tema-4-miltech/code
cargo build                      # збере бібліотеку курсу і всі програми уроків
```

У коді — один `use`. У бібліотеці курсу є коротке ім'я `tema4::mav` для того самого діалекту:

```rust
use mavlink::dialects::ardupilotmega::*;   // або: use tema4::mav::*;
```

### Повідомлення — це типи

У C library повідомлення збирали функцією з десятьма аргументами по порядку, а поля діставали
`*_decode`. У Rust повідомлення — звичайна структура з **іменованими** полями, а `enum` замінює
перевірку `msgid`:

```rust
// 1. Зібрати: ми (245, 190) — GCS, без автопілота, без режимів, стан «активний»
let hb = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
    custom_mode: 0,
    mavtype: MavType::MAV_TYPE_GCS,
    autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
    base_mode: MavModeFlag::empty(),
    system_status: MavState::MAV_STATE_ACTIVE,
    mavlink_version: 3,
});

// 2. Перетворити на байти (заголовок, payload без нулів у кінці, CRC)
let header = MavHeader { system_id: 245, component_id: 190, sequence: 0 };
let mut buf = Vec::new();
mavlink::write_v2_msg(&mut buf, header, &hb)?;
stream.write_all(&buf)?;

// 3. Розібрати потік байтів: reader повертає пакет, коли його зібрано і CRC збіглася
let mut reader = mavlink::MavlinkReader::new(&stream);
let raw = reader.read_any_raw_message::<MavMessage>()?;
let msg = MavMessage::parse(raw.version(), raw.message_id(), raw.payload())?;

// 4. Дістати поля: match за варіантом enum
if let MavMessage::HEARTBEAT(hb) = msg {
    let armed = hb.base_mode.contains(MavModeFlag::MAV_MODE_FLAG_SAFETY_ARMED);
}
```

Що дає типізація:

- **Переплутати поля неможливо.** Якщо забудеш поле, програма не скомпілюється. Решту полів
  можна заповнити нулями: `..Default::default()`.
- **Номери — enum, а не «магічні числа».** `mavtype` має тип `MavType`, `command` — `MavCmd`, `result` — `MavResult`.
  Число дістаємо так: `hb.mavtype as u8`.
- **Бітові поля — `bitflags`.** `base_mode` має тип `MavModeFlag`, біт перевіряє `.contains(...)`.
- **Рядки — `CharArray<N>`.** `STATUSTEXT.text` — 50 байтів. Нуля в кінці може не бути,
  тож `.to_str()` сам зупиняється на першому нулі або на 50-му байті. «Сміття» з C тут не буде (урок 4).

Головне про `MavlinkReader`: TCP і UART — це **потік байтів**, а не пакетів. Одне читання з
сокета може повернути пів пакета або три з половиною. Reader зберігає байти між викликами і
шукає в потоці стартовий байт. Зіпсовані пакети (CRC не збіглася) він відкидає сам. Пакети
MAVLink 1 (`0xFE`) і MAVLink 2 (`0xFD`) розуміє обидва.

Повідомлення, якого немає в діалекті, `MavMessage::parse` не розбере: поверне помилку. Нова
версія автопілота може мати нові повідомлення, тому програма таку помилку пропускає, а не падає.
Опис полів дивись у документації крейту (`cargo doc --open`, шукай `GLOBAL_POSITION_INT_DATA`)
або на <https://mavlink.io/en/messages/common.html>.

### TCP-клієнт і цикл з тайм-аутом

SITL — TCP-сервер на порту 5762, наша програма — клієнт (сокети детально — тема 5, урок 7):

```rust
let mut stream = match TcpStream::connect("127.0.0.1:5762") {
    Ok(s) => s,
    Err(e) => {
        println!("Не вдалося підключитися: {e}");
        return ExitCode::FAILURE;
    }
};
stream.set_read_timeout(Some(Duration::from_millis(200)))?;   // читання чекає не довше 200 мс
```

Програма має робити дві речі одночасно: **слухати** автопілот і **раз на секунду говорити** (HEARTBEAT).
Якщо читання блокується назавжди, HEARTBEAT запізниться, коли автопілот мовчить. Тому в
сокета є тайм-аут: читання повертає помилку `WouldBlock`/`TimedOut`, і цикл іде на нове коло:

```rust
loop {
    if last_hb.elapsed() >= Duration::from_secs(1) {     // пора сказати «я тут»
        last_hb = Instant::now();
        stream.write_all(&heartbeat_bytes(seq))?;
    }
    let raw = match reader.read_any_raw_message::<MavMessage>() {
        Ok(raw) => raw,
        Err(MessageReadError::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            continue;                                     // тайм-аут — це не помилка
        }
        Err(_) => break,                                  // з'єднання закрито
    };
    // ... MavMessage::parse, match ...
}
```

Це той самий «суперцикл» з тайм-аутами, що в прошивках теми 3 (замість `HAL_GetTick()` — `Instant`).

### Спільний модуль `src/link.rs`

`src/bin/lesson03_connect.rs` написано «вручну», щоб було видно кожен крок. Для наступних уроків
з'єднання робить сам крейт (`mavlink::connect`), а наш модуль `link` додає до нього HEARTBEAT і тайм-аути:

| Що | Що робить |
|---|---|
| `MavLink::open("tcpout:127.0.0.1:5762")?` | TCP-клієнт до SITL |
| `MavLink::open("serial:/dev/serial0:921600")?` | UART Raspberry Pi → TELEM2 контролера (8N1) |
| `MavLink::open("udpin:0.0.0.0:14550")?` | слухати UDP (так дані віддає MAVProxy або модем з Wi-Fi) |
| `link.send(&msg)?` | надіслати повідомлення |
| `link.recv(Duration::from_millis(100))?` | одне повідомлення: `Some((header, msg))`, `None` — тайм-аут, `Err(LinkLost)` — обрив. Попутно шле HEARTBEAT раз на секунду |
| `link.set_identity(1, 191, MavType::MAV_TYPE_ONBOARD_CONTROLLER)` | ми — бортовий комп'ютер, а не GCS |

Усередині `open` запускає **окремий потік**, який лише читає з'єднання і кладе повідомлення в
канал `mpsc` (тема 1, урок 17). Основна програма бере їх з `recv_timeout` — це і є тайм-аут.
Так з'єднання будь-якого типу поводиться однаково, хоч сокет, хоч UART.

У цьому сила модуля: програми уроків 4–9 **не знають**, сокет у них чи UART. На Raspberry Pi
(урок 8) змінюється лише рядок адреси в командному рядку.

## Запусти приклад

1. Термінал 1: `./scripts/run_sitl.sh`, підключи GCS до 5760.
2. Термінал 2:

```bash
cd tema-4-miltech/code
./scripts/run.sh lesson03_connect --hex      # те саме: cargo run -q --bin lesson03_connect -- --hex
```

**Що маєш побачити** (вивід з імітатора автопілота курсу з `--speedup 5`; у SITL рядки можуть
відрізнятися — див. пояснення нижче):

```
=== Запускаю lesson03_connect --hex ===
Підключаюся до tcp:127.0.0.1:5762 ...
Наш HEARTBEAT (21 Б): FD 09 00 00 00 F5 BE 00 00 00 00 00 00 00 06 08 00 04 03 1B 89
Отримано HEARTBEAT (21 Б): FD 09 00 00 00 01 01 00 00 00 00 00 00 00 02 03 01 03 03 F4 47
    старт 0xFD (MAVLink 2), len 9, seq 0, sysid 1, compid 1, msgid 0, CRC 0x47F4
Автопілот знайдено!
  sysid 1, compid 1
  тип апарата 2 (квадрокоптер), автопілот 3 (ArduPilot)
  custom_mode 0 (0 = STABILIZE), DISARMED
  протокол: MAVLink 2
Слухаю 5 с ...
Отримано HEARTBEAT (21 Б): FD 09 00 00 01 01 01 00 00 00 00 00 00 00 02 03 01 03 03 E4 C9
    старт 0xFD (MAVLink 2), len 9, seq 1, sysid 1, compid 1, msgid 0, CRC 0xC9E4
Отримано HEARTBEAT (21 Б): FD 09 00 00 02 01 01 00 00 00 00 00 00 00 02 03 01 03 03 C5 53
    старт 0xFD (MAVLink 2), len 9, seq 2, sysid 1, compid 1, msgid 0, CRC 0x53C5

msgid  назва                     кількість за 5 с
    0  HEARTBEAT                 25
Нерозпізнаних пакетів: 0
Готово.
```

Що тут видно: обидва пакети — MAVLink 2 (`FD`), наш розібраний вище по байтах. Імітатор курсу
запущено з `--speedup 5`, тому HEARTBEAT приходить 5 разів на секунду; справжній SITL шле його
раз на секунду. Якщо автопілот відповідає MAVLink 1 (`FE`, заголовок 6 байтів, msgid 1 байт),
reader розбере й такі пакети. Крім HEARTBEAT нічого не приходить: позицію й батарею автопілот шле,
лише коли попросиш (урок 4); у SITL у списку можуть бути й інші повідомлення (залежить від
параметрів `SRx_*`). «Нерозпізнані пакети» — ті, яких немає в діалекті ardupilotmega.

**Без SITL** програма чесно завершується з кодом 1:

```
Підключаюся до tcp:127.0.0.1:5762 ...
Не вдалося підключитися: Connection refused (os error 111)
Автопілот не знайдено. Чи запущено SITL і чи правильний порт (5762)?
```

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Програма на тому ж порту 5760, що й Mission Planner | Хтось один без даних | GCS — 5760, програма — `tcpout:127.0.0.1:5762` |
| SITL запущено, але GCS не підключена | `Connection refused` на 5762: SITL ще не відкрив SERIAL1 | Спершу підключи GCS до 5760 |
| `rustc` замість `cargo` для програми уроку | ``error[E0433]: cannot find module or crate `mavlink` in this scope`` | `cargo run --bin ...` з папки `code/` (там `Cargo.toml`, у ньому `mavlink`) |
| Діалект не ввімкнено у `features` | Компілятор не знаходить `ardupilotmega` у `mavlink::dialects` | `features = ["dialect-ardupilotmega", ...]` |
| Вважати, що одне читання з сокета = один пакет | Пакети «губляться» або ламаються | Читати через `MavlinkReader`: він сам збирає пакети з потоку |
| Читання без тайм-ауту | HEARTBEAT не йде, програма «висить», коли автопілот мовчить | `set_read_timeout` і `continue` на `WouldBlock` / `TimedOut` |
| `.unwrap()` на `MavMessage::parse` | Програма падає на першому незнайомому повідомленні | Пропусти помилку (`let Ok(msg) = ... else { continue }`) і рахуй такі пакети |

## Вправи

Файл: `code/lesson03/exercises.rs` — пакет MAVLink 2 **без бібліотеки**: еталонні байти
в `main()` — справжні пакети (наш HEARTBEAT і пакети, зібрані бібліотекою MAVLink).

```bash
cd tema-4-miltech/code/lesson03
rustc --edition 2024 exercises.rs && ./exercises
```

| № | Що зробити | Складність |
|---|---|---|
| 1 | `crc_accumulate` / `crc_x25` — CRC-16/MCRF4XX вручну; перевір на «123456789», нашому HEARTBEAT і пакеті MAVLink 1 | ★ |
| 2 | `read_u32_le` і `decode_heartbeat` — little-endian і розбір payload HEARTBEAT | ★ |
| 3 | `is_armed` і `copter_mode_name` — біт 7 `base_mode` і номер режиму | ★ |
| 4 | `pack_frame_v2` — запакувати кадр у `Vec<u8>` байт у байт як бібліотека (з обрізанням нулів і CRC_EXTRA) | ★★ |
| 5 | `parse_frame_v2` — розібрати й перевірити кадр: старт, довжина, прапорці, CRC; результат — `Option<Frame>` | ★★★ |
| 6 | SITL: запусти `lesson03_connect`, зупини SITL (`Ctrl+C`) посеред роботи — що надрукує програма? | ★ |
| 7 | SITL: запусти програму на порт 5760, коли GCS уже підключена. Опиши, що сталося і чому | ★ |

## Перевір себе

1. Навіщо CRC_EXTRA, якщо він навіть не передається?
<details><summary>Відповідь</summary>Він входить у CRC і залежить від опису полів повідомлення. Якщо в автопілота й GCS різні версії опису, CRC не зійдеться — пакет відкинуть, замість того щоб розібрати поля неправильно.</details>

2. Чому сокет читаємо через `MavlinkReader`, а не «один `read` = один пакет»?
<details><summary>Відповідь</summary>TCP і UART — потік байтів: одне читання може повернути частину пакета або кілька пакетів. Reader зберігає байти між викликами і повертає пакет, лише коли його повністю зібрано і CRC збіглася.</details>

3. Навіщо тайм-аут читання (`set_read_timeout`) у циклі?
<details><summary>Відповідь</summary>Щоб не блокуватися назавжди: раз на секунду ми мусимо надіслати HEARTBEAT, навіть якщо автопілот мовчить. Тайм-аут повертає `WouldBlock`/`TimedOut`, і цикл іде на нове коло.</details>

4. COMMAND_ACK має 10 байтів полів, а пакет з ним — лише 14 байтів. Чому?
<details><summary>Відповідь</summary>MAVLink 2 обрізає нулі в кінці payload: якщо додаткові поля нульові, передаються лише перші 2 байти (номер команди). 12 службових + 2 = 14.</details>

5. Що зміниться в програмах, коли вони переїдуть на Raspberry Pi на дроні?
<details><summary>Відповідь</summary>Лише адреса: `serial:/dev/serial0:921600` замість `tcpout:127.0.0.1:5762`. `mavlink::connect` усередині `link.rs` сам відкриє UART; решта коду та сама.</details>

## Коротко

- Пакет MAVLink 2: `FD len incompat compat seq sysid compid msgid[3] payload CRC[2]`, нулі в кінці payload обрізаються.
- CRC-16/MCRF4XX від `len` до кінця payload + CRC_EXTRA повідомлення.
- Крейт `mavlink` у `Cargo.toml` з `features` (діалект `ardupilotmega`, транспорти); версію фіксує `Cargo.lock`.
- Повідомлення — типи: `MavMessage::HEARTBEAT(HEARTBEAT_DATA { .. })` → `write_v2_msg` → `write_all`; `MavlinkReader` → `MavMessage::parse` → `match`.
- TCP-клієнт + тайм-аут читання + HEARTBEAT раз на секунду; `src/link.rs` — те саме для TCP, UDP і serial.
