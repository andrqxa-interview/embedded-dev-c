# Урок 6. tcpdump і Wireshark

> Тема 5 · аудиторія 5 год · самостійно 7 год

## Що вивчимо

- захоплювати трафік `tcpdump`: інтерфейси (`lo` для SITL), фільтри BPF, запис і читання `.pcap`;
- аналізувати в Wireshark: display-фільтри, Follow TCP Stream, рукостискання, ретрансміти;
- бачити MAVLink у сирих байтах: `0xFD` / `0xFE`, довжина, msgid;
- згенерувати Wireshark-дисектор MAVLink утилітою mavgen і підключити його;
- прочитати `.pcap` своєю програмою на Rust.

## Навіщо це дрону / embedded-розробнику

«Mission Planner не бачить дрон», «телеметрія приходить з затримкою», «команда не виконується» —
без захоплення трафіку це вгадування. З `tcpdump` за хвилину видно: чи є з'єднання, хто перший
замовк, чи є повтори, які повідомлення реально летять. Файл `.pcap` прикладають до тікета
([урок 8](08_bag_trekinh.md)) — і розробник бачить проблему, не маючи твого стенда. tcpdump/Wireshark —
обов'язкова вимога для всіх трьох ролей.

## Теорія

### tcpdump і Wireshark: хто що робить

| | tcpdump | Wireshark | tshark |
|---|---|---|---|
| Інтерфейс | термінал | графічний | термінал |
| Де | є на будь-якому Linux-сервері, Pi, у WSL | на ноутбуці інженера | там, де Wireshark |
| Сильна сторона | швидко зняти трафік на віддаленому вузлі | розбір протоколів, графіки, потоки | ті самі дисектори, що й Wireshark, у скриптах |

Типовий робочий процес: **знімаєш** `tcpdump -w` на борту/сервері → копіюєш `scp` → **аналізуєш** у Wireshark.

Встановлення: WSL/Linux — `sudo apt install tcpdump wireshark tshark`; macOS — `tcpdump` вбудований,
Wireshark — з wireshark.org або `brew install --cask wireshark`. У WSL зручно знімати `tcpdump`, а
відкривати файл у Wireshark для Windows.

### Інтерфейси

```bash
tcpdump -D            # список інтерфейсів
```

```
1.eth0 [Up, Running, Connected]
2.any (Pseudo-device that captures on all interfaces) [Up, Running]
3.lo [Up, Running, Loopback]
...
```

SITL і наша програма спілкуються через `127.0.0.1`, тобто через **loopback**: на Linux/WSL це `lo`,
на macOS — `lo0`. Трафік до радіомодема чи Pi — через `eth0`/`wlan0`. Найчастіша помилка —
знімати не на тому інтерфейсі й бачити «нічого».

### Основні ключі tcpdump

| Ключ | Що робить |
|---|---|
| `-i lo` | інтерфейс |
| `-n` | не перетворювати адреси й порти в імена (швидше і зрозуміліше) |
| `-c 20` | зупинитись після 20 пакетів |
| `-w file.pcap` | записати у файл (сирі пакети, для Wireshark) |
| `-r file.pcap` | прочитати з файлу замість інтерфейсу |
| `-X` | показати вміст у hex і ASCII |
| `-A` | тільки ASCII (для текстових протоколів) |
| `-e` | показати MAC-адреси (L2) |
| `-v` | більше деталей заголовків |

`tcpdump` потребує прав root: `sudo tcpdump ...`. Пишучи файл, на Ubuntu він скидає права до
користувача `tcpdump`, тому пиши в `/tmp`: `-w /tmp/sitl.pcap`, а потім копіюй куди треба.

### Фільтри захоплення (BPF)

Фільтр у кінці команди відбирає пакети **ще в ядрі** — у файл потрапить тільки потрібне.

| Фільтр | Що ловить |
|---|---|
| `tcp port 5760` | TCP з портом 5760 у будь-якому напрямку (SITL ↔ наземна станція) |
| `udp port 14550` | MAVLink по UDP |
| `host 192.168.1.50` | усе з/до цієї адреси |
| `src host 10.20.0.5` / `dst port 22` | тільки звідти / тільки туди |
| `net 10.20.0.0/24` | уся підмережа |
| `icmp` | ping |
| `arp` | ARP-запити й відповіді |
| `tcp port 5760 and not tcp port 22` | поєднання: `and`, `or`, `not`, дужки |
| `'tcp[tcpflags] & tcp-syn != 0'` | тільки пакети з SYN (початки з'єднань) |

### Знімаємо трафік SITL

Терміналів три (зручно в `tmux`, [урок 1](01_linux_pohlybleno.md)):

```bash
# термінал 1 — захоплення
sudo tcpdump -i lo -n tcp port 5760 -w /tmp/sitl.pcap
# термінал 2 — SITL (тема 4, урок 2), термінал 3 — наземна станція підключається до 5760
```

Немає SITL під рукою (або ти на macOS без нього)? Не біда: файл `code/lesson06/sitl_mavlink.pcap` —
уже готовий запис такої сесії, і весь урок можна пройти з ним. У записі «борт» слухає TCP 5760 і шле
HEARTBEAT, SYS_STATUS (батарея) і GLOBAL_POSITION_INT, а «станція» підключається і шле свій HEARTBEAT —
62 пакети, ~3 с. Свій запис знімеш тією самою командою, коли запустиш SITL з теми 4 (у WSL або Linux)
і підключиш до нього Mission Planner.

> Для викладача: у `dlya-vykladacha/instrumenty/` лежить `mavlink_demo.py` — допоміжний генератор такого трафіку без
> ArduPilot (ним і знято `sitl_mavlink.pcap`). Слухачам він не потрібен.

Почитаємо готовий запис:

```bash
tcpdump -n -r sitl_mavlink.pcap | head -8
```

```
19:10:03.685186 IP 127.0.0.1.43774 > 127.0.0.1.5760: Flags [S], seq 180013617, win 65495, options [mss 65495,sackOK,TS val 1055936481 ecr 0,nop,wscale 10], length 0
19:10:03.685202 IP 127.0.0.1.5760 > 127.0.0.1.43774: Flags [S.], seq 1427340383, ack 180013618, win 65483, options [mss 65495,sackOK,TS val 4041418463 ecr 1055936481,nop,wscale 10], length 0
19:10:03.685215 IP 127.0.0.1.43774 > 127.0.0.1.5760: Flags [.], ack 1, win 64, options [nop,nop,TS val 1055936481 ecr 4041418463], length 0
19:10:03.685567 IP 127.0.0.1.43774 > 127.0.0.1.5760: Flags [P.], seq 1:22, ack 1, win 64, options [nop,nop,TS val 1055936481 ecr 4041418463], length 21
19:10:03.685584 IP 127.0.0.1.5760 > 127.0.0.1.43774: Flags [.], ack 22, win 64, options [nop,nop,TS val 4041418463 ecr 1055936481], length 0
19:10:03.685914 IP 127.0.0.1.5760 > 127.0.0.1.43774: Flags [P.], seq 1:22, ack 22, win 64, options [nop,nop,TS val 4041418463 ecr 1055936481], length 21
19:10:03.685938 IP 127.0.0.1.43774 > 127.0.0.1.5760: Flags [.], ack 22, win 64, options [nop,nop,TS val 1055936481 ecr 4041418463], length 0
19:10:03.686033 IP 127.0.0.1.5760 > 127.0.0.1.43774: Flags [P.], seq 22:65, ack 22, win 64, options [nop,nop,TS val 4041418464 ecr 1055936481], length 43
```

Як читати: `час IP відправник.порт > отримувач.порт: Flags [...]`. Прапорці: `S` SYN, `.` ACK,
`P` PUSH (є дані), `F` FIN, `R` RST. Перші три рядки — рукостискання ([урок 2](02_merezhi_osnovy.md)).
`length 21` — 21 байт даних: рівно один MAVLink 2 HEARTBEAT (10 заголовок + 9 даних + 2 CRC).

### MAVLink у сирих байтах

```bash
tcpdump -n -r sitl_mavlink.pcap -X 'tcp[tcpflags] & tcp-push != 0' | head -14
```

Фрагмент (пакет SYS_STATUS від борту, 43 байти даних):

```
19:10:03.686033 IP 127.0.0.1.5760 > 127.0.0.1.43774: Flags [P.], seq 22:65, ack 22, win 64, ...
	0x0000:  4500 005f 04a4 4000 4006 37f3 7f00 0001  E.._..@.@.7.....
	0x0010:  7f00 0001 1680 aafe 5513 7c75 0aba ca47  ........U.|u...G
	0x0020:  8018 0040 fe53 0000 0101 080a f0e3 26e0  ...@.S........&.
	0x0030:  3ef0 4fe1 fd1f 0000 0101 0101 0000 0000  >.O.............
	0x0040:  0000 0000 0000 0000 0000 f401 a230 f005  .............0..
	0x0050:  0000 0000 0000 0000 0000 0000 5791 d3    ............W..
```

`-X` показує з IP-заголовка (`45` = IPv4, 20 байтів). Після 20 байтів IP і 32 байтів TCP (з адреси
`0x0034`) починається MAVLink:

```
fd  1f  00  00  01  01  01  01 00 00   00 00 ... a2 30 ...   57 91
│   │   │   │   │   │   │   └──┬───┘   └── дані 31 Б ──┘     CRC
│   │   │   │   │   │   │      msgid = 0x000001 = 1 (SYS_STATUS), 3 байти little-endian
│   │   │   │   │   │   compid 1 (автопілот)
│   │   │   │   │   sysid 1 (борт №1)
│   │   │   │   seq 1 (номер повідомлення, 0..255 по колу)
│   │   │   compat_flags
│   │   incompat_flags (біт 0 = є підпис)
│   len = 0x1f = 31 байт даних
стартовий байт: 0xFD = MAVLink 2  (0xFE = MAVLink 1)
```

У даних `a2 30` — це `0x30a2` = 12450 мВ: напруга батареї 12.45 В (little-endian). Повний розмір
повідомлення MAVLink 2: 10 + len + 2 (+13, якщо підписане); MAVLink 1: 6 + len + 2.

Важливо: TCP — потік, тож в одному сегменті може бути кілька повідомлень або пів повідомлення.
Розбирач шукає `0xFD`/`0xFE` і перевіряє CRC — як автомат з [теми 3, урок 14](../tema-3-embedded/14_mini_proekt_telemetriya.md).

### Wireshark: display-фільтри

Відкрий `sitl_mavlink.pcap` у Wireshark (File → Open). **Display-фільтр** (рядок угорі) лише
ховає зайве у вже захопленому — синтаксис інший, ніж у BPF:

| Display-фільтр | Що показує |
|---|---|
| `tcp.port == 5760` | трафік SITL |
| `ip.addr == 192.168.1.50` | з/до адреси |
| `tcp.flags.syn == 1` | початки з'єднань |
| `tcp.flags.reset == 1` | аварійні обриви (RST) |
| `tcp.analysis.retransmission` | повторні передачі |
| `tcp.len > 0` | тільки сегменти з даними (без порожніх ACK) |
| `icmp \|\| arp` | ping і ARP |

Корисне меню:
- **Analyze → Follow → TCP Stream** — весь діалог одного з'єднання підряд, кольорами сторін
  (вибери *Show data as: Hex Dump*, щоб бачити MAVLink-байти);
- **Statistics → Conversations** — хто з ким і скільки байтів;
- **Statistics → I/O Graphs** — пакетів за секунду (видно, коли телеметрія «заїкається»).

Те саме в терміналі через `tshark`:

```bash
tshark -r sitl_mavlink.pcap -Y "tcp.flags.syn==1 || tcp.flags.reset==1"
```

```
    1   0.000000    127.0.0.1 → 127.0.0.1    TCP 74 43774 → 5760 [SYN] Seq=0 Win=65495 Len=0 MSS=65495 SACK_PERM TSval=1055936481 TSecr=0 WS=1024
    2   0.000016    127.0.0.1 → 127.0.0.1    TCP 74 5760 → 43774 [SYN, ACK] Seq=0 Ack=1 Win=65483 Len=0 MSS=65495 SACK_PERM TSval=4041418463 TSecr=1055936481 WS=1024
   62   3.017988    127.0.0.1 → 127.0.0.1    TCP 66 5760 → 43774 [RST, ACK] Seq=625 Ack=400 Win=65536 Len=0 TSval=4041421481 TSecr=1055938984
```

З'єднання завершилось **RST**, а не FIN: «борт» закрив сокет, коли в ньому лишались непрочитані
дані. У тікеті це деталь, яку варто згадати.

```bash
tshark -r sitl_mavlink.pcap -Y tcp.analysis.retransmission
```

```
   15   0.008906    127.0.0.1 → 127.0.0.1    TCP 87 [TCP Retransmission] 43774 → 5760 [PSH, ACK] Seq=64 Ack=105 Win=65536 Len=21 TSval=1055936490 TSecr=1055936482
```

Справжній **ретрансміт** навіть на `lo`: сегмент повторено через 8 мс. Поодинокі — норма, сотні за
хвилину на радіоканалі — тікет «погана якість зв'язку».

### Дисектор MAVLink для Wireshark

Wireshark «з коробки» не знає MAVLink і показує просто `TCP ... Len=21`. Дисектор (розбирач) на
Lua генерує утиліта **mavgen** — офіційний генератор MAVLink: з тих самих XML-описів повідомлень, з яких
зроблено крейт `mavlink` з [теми 4](../tema-4-miltech/README.md), вона вміє робити код для різних мов (тут `--lang=WLua`). mavgen написаний
на Python, але програмувати на ньому не треба: це звичайна утиліта командного рядка, як `cargo`, і ставиться
одним пакетом `pymavlink`. XML-описи повідомлень уже лежать усередині пакета:
`pymavlink/dialects/v20/common.xml`, `ardupilotmega.xml` тощо.

```bash
python3 -m venv ~/mavenv                 # окреме оточення для утиліти, щоб не чіпати системні пакети
source ~/mavenv/bin/activate
pip install pymavlink
XML=$(python3 -c "import pymavlink, os; print(os.path.join(os.path.dirname(pymavlink.__file__), 'dialects', 'v20', 'common.xml'))")
python3 -m pymavlink.tools.mavgen --lang=WLua --wire-protocol=2.0 --output=mavlink_2_common.lua "$XML"
```

**Що маєш побачити:**

```
Found 210 MAVLink message types in 3 XML files
Generating mavlink_2_common.lua
Generating preamble
Generating epilog
Generated mavlink_2_common.lua OK
```

Рядок `XML=...` лише знаходить, де всередині встановленого пакета лежить `common.xml`. Готовий
`mavlink_2_common.lua` можна й не генерувати самому — попроси у викладача. (Кількість повідомлень залежить від версії pymavlink.) Для ArduPilot краще взяти `ardupilotmega.xml`
замість `common.xml` — у ньому ще й повідомлення, специфічні для ArduPilot. Якщо працюєш з репозиторієм
mavlink (`git clone https://github.com/mavlink/mavlink`), шлях інший: `message_definitions/v1.0/common.xml`.

Згенерований файл (~3 МБ) сам реєструє MAVLink на портах UDP 14550, 14580, 18570 і TCP 5760–5763.

**Підключення до Wireshark:**
1. **Help → About Wireshark → Folders** — знайди рядок **Personal Lua Plugins** (на Linux і macOS
   зазвичай `~/.local/lib/wireshark/plugins`, на Windows `%APPDATA%\Wireshark\plugins`). Папки може
   ще не бути — створи.
2. Скопіюй туди `mavlink_2_common.lua` (з WSL: `cp mavlink_2_common.lua /mnt/c/Users/<ім'я>/AppData/Roaming/Wireshark/plugins/`).
3. **Analyze → Reload Lua Plugins** або перезапусти Wireshark.
4. Фільтр `mavlink_proto` — тепер у колонці Protocol написано **MAVLink 2.0**, а в Info — назва повідомлення.

Не запускай Wireshark через `sudo`: від root Lua-плагіни не завантажуються. На Ubuntu дозволь захоплення
звичайному користувачу: `sudo dpkg-reconfigure wireshark-common` (відповісти *Yes*),
`sudo usermod -aG wireshark $USER`, вийти й зайти знову.

Те саме в tshark (без встановлення плагіна, звичайним користувачем):

```bash
tshark -r sitl_mavlink.pcap -X lua_script:mavlink_2_common.lua -Y mavlink_proto | head -5
```

```
    4   0.000381    127.0.0.1 → 127.0.0.1    MAVLink 2.0 87 HEARTBEAT
    6   0.000728    127.0.0.1 → 127.0.0.1    MAVLink 2.0 87 HEARTBEAT
    8   0.000847    127.0.0.1 → 127.0.0.1    MAVLink 2.0 109 SYS_STATUS
   10   0.000882    127.0.0.1 → 127.0.0.1    MAVLink 2.0 106 GLOBAL_POSITION_INT
   12   0.001006    127.0.0.1 → 127.0.0.1    MAVLink 2.0 87 HEARTBEAT
```

Display-фільтри по полях MAVLink: `mavlink_proto.msgid == 33`, `mavlink_proto.sysid == 1`,
`mavlink_proto.SYS_STATUS_voltage_battery < 11000` (батарея нижче 11 В). Вивести поля таблицею:

```bash
tshark -r sitl_mavlink.pcap -X lua_script:mavlink_2_common.lua -Y 'mavlink_proto.msgid == 1' \
       -T fields -e frame.number -e mavlink_proto.SYS_STATUS_voltage_battery -e mavlink_proto.SYS_STATUS_battery_remaining
```

```
8	12450	87
18	12450	87
27	12450	87
...
```

### Формат .pcap

Файл `.pcap` простий — його легко прочитати самому:

```
глобальний заголовок, 24 байти (зміщення: поле(розмір)):
  0 magic(4) | 4 version_major(2) | 6 version_minor(2) | 8 thiszone(4) | 12 sigfigs(4) | 16 snaplen(4) | 20 linktype(4)

далі для кожного пакета:
  заголовок запису, 16 байтів:  0 ts_sec(4) | 4 ts_usec(4) | 8 incl_len(4) | 12 orig_len(4)
  дані: incl_len байтів (кадр Ethernet: MAC, IP, TCP, MAVLink ...)
```

- Заголовки pcap — у порядку байтів машини, що знімала (практично завжди **little-endian**): у файлі
  перші байти `d4 c3 b2 a1` — це magic `0xa1b2c3d4`. Якщо прочитав `0xd4c3b2a1` — файл з big-endian машини.
  `0xa1b23c4d` — час у наносекундах.
- `incl_len` — скільки байтів збережено, `orig_len` — скільки було в мережі (менше, якщо обрізав snaplen).
- `linktype` 1 — Ethernet (Linux `lo` теж), 0 — loopback macOS (`lo0`, 4 байти заголовка замість 14).
- Сучасний Wireshark за замовчуванням зберігає **.pcapng** — інший формат. Для вправ: File → Save As → *Wireshark/tcpdump - pcap*.
- Дані пакетів усередині — у мережевому порядку (big-endian), MAVLink — little-endian. Три різні порядки в одному файлі!

## Запусти приклад

`example.rs` читає `.pcap` (`std::fs::read` — весь файл у `Vec<u8>`), рахує пакети і байти, дістає дані TCP і рахує MAVLink за msgid
(перше повідомлення в кожному сегменті):

```bash
cd tema-5-merezhi-instrumenty/code/lesson06
rustc --edition 2024 example.rs && ./example sitl_mavlink.pcap
```

**Що маєш побачити:**

```
Файл: sitl_mavlink.pcap, 6180 байтів
Версія 2.4, snaplen 262144, linktype 1 (1 = Ethernet, 0 = loopback macOS)
Пакетів: 62, байтів у пакетах: 5164, тривалість ~3 с
З даними (не порожні ACK): 38
MAVLink 2 за msgid (перше повідомлення в кожному пакеті):
  0 HEARTBEAT: 26
  1 SYS_STATUS: 6
  33 GLOBAL_POSITION_INT: 6
```

Перевірка: 24 + 62 × 16 + 5164 = 6180 — розмір файлу зійшовся. Wireshark нарахує HEARTBEAT **25**, а не
26: ретрансміт (пакет 15) він не рахує вдруге, а наш простий лічильник — рахує. Такі розбіжності між
інструментами і треба вміти пояснити.

Тепер зніми свій файл зі справжнього SITL і запусти приклад на ньому.

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Знімати на `eth0`, коли трафік іде через `127.0.0.1` | «0 packets captured» | `-i lo` (macOS `-i lo0`) |
| `tcpdump` без `sudo` | `You don't have permission ...` | `sudo tcpdump ...` |
| `-w ~/sitl.pcap` | `Permission denied` (tcpdump скидає права) | пиши в `/tmp/sitl.pcap`, потім копіюй |
| Плутати BPF і display-фільтр | `tcp port 5760` у Wireshark — помилка синтаксису | BPF: `tcp port 5760`; display: `tcp.port == 5760` |
| Wireshark через `sudo` | Lua-дисектор не працює, ризики безпеки | група `wireshark`, запуск звичайним користувачем |
| Чекати 1 TCP-сегмент = 1 MAVLink | розбір ламається на склеєних/розрізаних повідомленнях | шукати `0xFD`/`0xFE` у потоці, збирати в буфер |
| Відкрити `.pcapng` своєю програмою | «Це не pcap» | зберегти як pcap або `tcpdump -w` |
| Читати поле за межами `incl_len` через `pkt[i]` | паніка `index out of bounds: the len is ... but the index is ...` на чужому чи обрізаному файлі | спершу перевір довжину; `pkt.get(a..b)` повертає `None` замість паніки |
| Знімати «все підряд» годину | файл на гігабайти, нічого не знайти | фільтр BPF + `-c` або ротація `-C`/`-G` |
| Захоплювати чужу мережу | порушення закону і правил | тільки свої інтерфейси, стенди і мережі, де маєш дозвіл |

## Вправи

### Код (exercises.rs)

Файл: `code/lesson06/exercises.rs`, запускай з папки `code/lesson06` (вправа 6 читає `sitl_mavlink.pcap`).

| № | Що зробити | Складність |
|---|---|---|
| 1 | `read_u32le` — число з 4 байтів little-endian | ★ |
| 2 | `parse_global_header` — magic (мікро-/наносекунди), версія, snaplen, linktype | ★★ |
| 3 | `read_packets` — усі записи у `Vec<Packet>` (дані — зріз `&[u8]` усередині файлу), обрізаний останній відкинути | ★★ |
| 4 | `total_bytes` — сума байтів пакетів | ★ |
| 5 | `find_mavlink` — усі msgid у потоці (MAVLink 1 і 2, підпис, сміття, обрізане повідомлення) | ★★★ |
| 6 | `load_file` (`std::fs::read`) + перевірка на справжньому `sitl_mavlink.pcap`: 62 пакети, 5164 байти | ★ |

```bash
rustc --edition 2024 exercises.rs && ./exercises
```

### Практика з інструментами

| № | Що зробити | Складність |
|---|---|---|
| 1 | `tcpdump -n -r sitl_mavlink.pcap` — знайди рукостискання і RST, випиши номери пакетів | ★ |
| 2 | Згенеруй дисектор, підключи до Wireshark, відфільтруй `mavlink_proto.msgid == 33` і знайди висоту `relative_alt` в останньому пакеті | ★★ |
| 3 | Зніми власний запис SITL на 30 с з `-w /tmp/my.pcap`, у Wireshark побудуй I/O Graph з фільтром `mavlink_proto.msgid == 0`: скільки HEARTBEAT за секунду? | ★★ |
| 4 | Під час запису зупини «станцію» Ctrl+C. Знайди в записі, хто і як закрив з'єднання (FIN чи RST) | ★★★ |

## Перевір себе

1. Чим фільтр захоплення відрізняється від display-фільтра?
   <details><summary>Відповідь</summary>Фільтр захоплення (BPF, <code>tcp port 5760</code>) відбирає пакети ще під час запису — решта не потрапить у файл. Display-фільтр Wireshark (<code>tcp.port == 5760</code>) тільки ховає пакети при перегляді; файл не змінюється.</details>
2. Як за першим байтом даних відрізнити MAVLink 1 від MAVLink 2 і де шукати msgid?
   <details><summary>Відповідь</summary><code>0xFE</code> — MAVLink 1, msgid — 1 байт на зміщенні 5. <code>0xFD</code> — MAVLink 2, msgid — 3 байти little-endian на зміщеннях 7–9.</details>
3. Чому в `sitl_mavlink.pcap` 62 пакети, а MAVLink-повідомлень помітно менше?
   <details><summary>Відповідь</summary>Частина пакетів — службові TCP: рукостискання, порожні ACK-підтвердження, RST. Дані несуть тільки 38 сегментів.</details>
4. На якому інтерфейсі знімати трафік між SITL і Mission Planner у WSL?
   <details><summary>Відповідь</summary>На <code>lo</code> у WSL: SITL слухає <code>127.0.0.1:5760</code>, тому <code>sudo tcpdump -i lo -n tcp port 5760</code>.</details>
5. Що означає `[TCP Retransmission]` і коли це проблема?
   <details><summary>Відповідь</summary>Відправник не отримав вчасно підтвердження і повторив сегмент. Поодинокі повтори — норма; багато повторів означають втрати в каналі, перевантаження або проблему з обладнанням.</details>

## Коротко

- `sudo tcpdump -i lo -n tcp port 5760 -w /tmp/sitl.pcap` — запис SITL; `-r` — читання; `-X` — байти.
- BPF (`tcp port 5760`) — при захопленні; display-фільтри (`tcp.port == 5760`) — у Wireshark.
- Follow TCP Stream, Conversations, `tcp.analysis.retransmission`, SYN/RST — головні інструменти діагностики.
- MAVLink: `0xFD` (v2: len, flags, seq, sysid, compid, msgid 3 Б) / `0xFE` (v1); дисектор — `mavgen --lang=WLua`.
- `.pcap` = 24 байти заголовка + записи (16 байтів + дані), little-endian, magic `0xa1b2c3d4`.
