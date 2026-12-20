# Урок 11. Технічна англійська (Technical English)

> Тема 5 · аудиторія 3 год · самостійно 3 год

## Що вивчимо

- робочий словник інженера: ~170 термінів EN → UA з прикладами (embedded, мова Rust, мережі, Linux, дрони, тестування, Git);
- як читати datasheet: де pinout, electrical characteristics, register map — на прикладі STM32 і BMP280;
- шаблонні фрази для баг-репорту, коміту, pull request, стендапу і співбесіди;
- типові помилки українців у технічній англійській;
- самоперевірка: переклад 10 речень.

## Навіщо це дрону / embedded-розробнику

Документація STM32, ArduPilot, MAVLink, Linux — англійською. Тікети, коміти й код-рев'ю в більшості
компаній — англійською, навіть якщо команда україномовна. Вимога **Technical English Intermediate+**
означає не «вільно говорити про погоду», а: прочитати datasheet, написати зрозумілий баг-репорт і коміт,
коротко розповісти на стендапі, що зроблено, і пояснити на співбесіді, як ти шукав баг.

Це не урок граматики. Мета — **практичний мінімум**, який закриває 80% робочих ситуацій.

## Теорія

### Словник: embedded і електроніка

| EN | UA | Приклад |
|---|---|---|
| microcontroller (MCU) | мікроконтролер | The MCU runs at 180 MHz. |
| firmware | прошивка | Flash the new firmware to the board. |
| to flash | прошити | I flashed the board via ST-LINK. |
| peripheral | периферія (UART, SPI, таймер) | The SPI peripheral is not clocked. |
| register | регістр | Set bit 5 in the ODR register. |
| pin / pinout | вивід / розпіновка | Check the pinout before wiring. |
| GPIO | порт введення-виведення | Configure PA5 as a GPIO output. |
| pull-up resistor | підтягувальний резистор | I2C lines need pull-up resistors. |
| interrupt / ISR | переривання / обробник | Keep the ISR short. |
| timer | таймер | The timer generates a 50 Hz PWM signal. |
| PWM (duty cycle) | ШІМ (коефіцієнт заповнення) | Set the duty cycle to 7.5%. |
| ADC | АЦП | The ADC reads the battery voltage. |
| clock / clock source | тактування / джерело тактування | The external crystal is the clock source. |
| baud rate | швидкість (бод) | The GPS uses 9600 baud by default. |
| bus | шина | Two sensors share the I2C bus. |
| ground (GND) | земля, загальний провід | Connect the grounds together. |
| supply voltage | напруга живлення | The supply voltage is 3.3 V. |
| current draw | споживаний струм | The current draw is 15 mA in sleep mode. |
| watchdog | сторожовий таймер | The watchdog resets the MCU if the loop hangs. |
| bootloader | завантажувач | Hold BOOT0 to enter the bootloader. |
| debugger / breakpoint | відлагоджувач / точка зупинки | Set a breakpoint in the ISR. |
| stack overflow | переповнення стеку | The task crashed because of a stack overflow. |
| heap | купа | Avoid heap allocation in the control loop. |
| real-time | реального часу | FreeRTOS is a real-time operating system. |
| task / scheduler | задача / планувальник | The scheduler switches tasks every tick. |
| mutex / semaphore | м'ютекс / семафор | Protect the buffer with a mutex. |
| ring buffer | кільцевий буфер | UART data goes into a ring buffer. |
| checksum / CRC | контрольна сума | The packet is dropped on CRC mismatch. |
| endianness (little-endian) | порядок байтів | MAVLink fields are little-endian. |
| datasheet | технічна документація на чип | According to the datasheet, the max current is 25 mA. |

### Словник: мова Rust і збірка

| EN | UA | Приклад |
|---|---|---|
| crate / module | крейт (пакет) / модуль | Move the parser into its own module. |
| dependency / lock file | залежність / файл фіксації версій | Commit `Cargo.lock` so CI builds the same versions. |
| ownership / borrowing | володіння / позичання | The buffer is borrowed, not moved. |
| lifetime | час життя (посилання) | The packet can't outlive the capture buffer. |
| borrow checker | перевірка позичань у компіляторі | The borrow checker rejects two mutable references. |
| reference / mutable reference | посилання / змінне посилання | Pass a mutable reference to the ring buffer. |
| trait / generic | трейт / узагальнений тип | Hide the LED behind a trait so tests can use a fake. |
| closure | замикання | Pass the ADC reader as a closure. |
| struct / enum / match | структура / перелічення / зіставлення | `match` must cover every enum variant. |
| macro | макрос | `check!` is a macro, not a function. |
| slice / out of bounds | зріз / вихід за межі | Indexing out of bounds panics instead of reading garbage. |
| panic / unwrap | паніка (аварійна зупинка) / «розпакувати або впасти» | Don't `unwrap()` data that comes from the network. |
| `Option` / `Result` | «є або немає» / «успіх або помилка» | The parser returns `None` on a bad checksum. |
| error propagation (`?`) | передати помилку нагору | Use `?` instead of `unwrap()` in `main`. |
| integer overflow / integer division | переповнення цілого / ціле ділення | The root cause was integer division. |
| cast / type conversion | приведення типу / перетворення | Use `u16::from(cells)` instead of an `as` cast. |
| `unsafe` | небезпечний блок (компілятор не перевіряє) | Keep `unsafe` in the HAL, not in the logic. |
| `no_std` / target | без стандартної бібліотеки / цільова платформа | The firmware is `no_std` and builds for `thumbv7em-none-eabihf`. |
| compiler warning / lint | попередження компілятора / правило clippy | Fix all clippy lints before review. |
| formatter | форматувальник коду | CI fails if `cargo fmt --check` finds a diff. |
| linker error | помилка лінкера | The linker error says `memory.x` is missing. |
| release build / debug build | оптимізована / налагоджувальна збірка | Overflow panics only in the debug build. |

### Словник: мережі

| EN | UA | Приклад |
|---|---|---|
| network interface | мережевий інтерфейс | The capture runs on the loopback interface. |
| IP address | IP-адреса | The companion has a static IP address. |
| subnet / subnet mask | підмережа / маска | Both hosts must be in the same subnet. |
| default gateway | шлюз за замовчуванням | The default gateway is 192.168.1.1. |
| routing table | таблиця маршрутизації | Add a static route to the routing table. |
| hop | перехід (через роутер) | The packet takes two hops. |
| switch / router | комутатор / маршрутизатор | The camera is connected to port 3 of the switch. |
| broadcast | широкомовна розсилка | ARP requests are broadcast. |
| VLAN / trunk port | VLAN / магістральний порт | VLAN 20 is allowed on the trunk port. |
| packet / frame | пакет / кадр | The frame is 106 bytes long. |
| header / payload | заголовок / корисні дані | The UDP header is 8 bytes. |
| port (TCP/UDP) | порт | SITL listens on TCP port 5760. |
| socket | сокет | Open a UDP socket and bind it. |
| to bind / to listen | прив'язати / слухати | The server binds to 0.0.0.0. |
| handshake | рукостискання | The TCP handshake completed. |
| retransmission | повторна передача | We see many retransmissions on the radio link. |
| packet loss | втрата пакетів | Packet loss is 3%. |
| latency | затримка | Telemetry latency is about 200 ms. |
| bandwidth / throughput | смуга / пропускна здатність | Video uses most of the bandwidth. |
| jitter | коливання затримки | High jitter breaks the video stream. |
| timeout | тайм-аут | The connection timed out. |
| to capture traffic | захопити трафік | Capture the traffic with tcpdump. |
| filter | фільтр | Apply the display filter `tcp.port == 5760`. |
| DNS / to resolve | DNS / розпізнати ім'я | The hostname does not resolve. |
| NAT | трансляція адрес | The modem is behind NAT. |
| firewall | міжмережевий екран | The firewall blocks UDP 14550. |

### Словник: Linux

| EN | UA | Приклад |
|---|---|---|
| shell / terminal | оболонка / термінал | Run the command in the shell. |
| path | шлях | Add the folder to your PATH. |
| environment variable | змінна середовища | Set `RUST_BACKTRACE=1` to see the backtrace. |
| permission denied | доступ заборонено | I got "Permission denied" when opening /dev/ttyUSB0. |
| owner / group | власник / група | Change the owner with chown. |
| root / superuser | адміністратор | Don't run Wireshark as root. |
| process / PID | процес / ідентифікатор | Find the PID of the logger. |
| to kill a process | завершити процес | Kill the process with SIGTERM first. |
| signal | сигнал | The service handles SIGTERM gracefully. |
| service / daemon | сервіс / демон | The telemetry service failed to start. |
| to enable (a service) | увімкнути автозапуск | Enable the service so it starts on boot. |
| log / journal | журнал | Check the journal for errors. |
| package / package manager | пакет / менеджер пакетів | Install it with the package manager. |
| dependency | залежність | The build fails because of a missing dependency. |
| pipe / redirect | конвеєр / перенаправлення | Pipe the output to grep. |
| exit code | код виходу | The script returns exit code 1 on error. |
| script | скрипт | I wrote a bash script to parse the logs. |
| remote host | віддалений вузол | Copy the file to the remote host with scp. |
| SSH key | SSH-ключ | Add your public SSH key to the server. |
| to mount | змонтувати | The SD card is mounted at /media/pi. |

### Словник: дрони і автопілот

| EN | UA | Приклад |
|---|---|---|
| UAV / drone | БПЛА / дрон | The UAV returned home safely. |
| autopilot / flight controller | автопілот / польотний контролер | The flight controller runs ArduPilot. |
| ground control station (GCS) | наземна станція керування | Connect the GCS to TCP 5760. |
| companion computer | бортовий комп'ютер | The companion computer streams video. |
| telemetry | телеметрія | Telemetry is sent at 4 Hz. |
| heartbeat | серцебиття (сигнал «я живий») | No heartbeat for 3 seconds. |
| to arm / disarm | увімкнути / вимкнути мотори | The vehicle refuses to arm. |
| takeoff / landing | зліт / посадка | Takeoff to 10 m. |
| flight mode | режим польоту | Switch the flight mode to GUIDED. |
| waypoint / mission | точка маршруту / місія | The mission has five waypoints. |
| geofence | геозона | The vehicle breached the geofence. |
| return to launch (RTL) | повернення додому | RTL is triggered on low battery. |
| failsafe | аварійний захист | The radio failsafe did not trigger. |
| altitude / heading | висота / курс | Altitude is relative to home. |
| attitude (roll, pitch, yaw) | орієнтація (крен, тангаж, рискання) | Attitude is reported in degrees. |
| GPS fix / satellites | фіксація GPS / супутники | We have a 3D fix with 12 satellites. |
| battery cell / voltage sag | банка батареї / просідання напруги | Voltage sags under load. |
| ESC / motor / propeller | регулятор / мотор / пропелер | Remove the propellers before testing. |
| parameter | параметр | Set the parameter FENCE_ENABLE to 1. |
| simulator (SITL) | симулятор | The bug reproduces in SITL. |

### Словник: тестування і баг-трекінг

| EN | UA | Приклад |
|---|---|---|
| bug / defect / issue | помилка / дефект / тікет | I filed an issue on GitHub. |
| to reproduce (repro) | відтворити | I can't reproduce it on my machine. |
| steps to reproduce | кроки відтворення | Please add steps to reproduce. |
| expected / actual result | очікуваний / фактичний результат | Expected: 94%. Actual: 77%. |
| workaround | обхідний шлях | As a workaround, restart the service. |
| root cause | першопричина | The root cause was integer division. |
| regression | регресія (повернення старого бага) | This is a regression from v1.3. |
| severity / priority | серйозність / пріоритет | Severity: major, priority: high. |
| edge case | граничний випадок | Zero cells is an edge case. |
| flaky test | нестабільний тест | The SITL test is flaky: it fails 1 in 20 runs. |
| unit / integration test | модульний / інтеграційний тест | Add a unit test for the parser. |
| test case / test plan | тест-кейс / тест-план | The test plan has 40 test cases. |
| test fixture (setUp / tearDown) | підготовка і прибирання для тесту | Each test builds its own fake, so we need no setUp. |
| fake / stub / mock | заглушка замість справжнього модуля | The test uses a fake ADC. |
| to pass / to fail | пройти / впасти (про тест) | Two tests fail on the beta toolchain. |
| test coverage | покриття тестами | Coverage is 80%. |
| assertion | перевірка (assert) | The assertion failed on line 42. |
| crash / hang / freeze | падіння / зависання | The app crashes on startup. |
| intermittent | періодичний, нестабільний | An intermittent CRC error. |
| log / stack trace | журнал / стек викликів | Attach the full stack trace. |
| triage | розбір і сортування тікетів | We triage new issues every morning. |
| duplicate | дубль | Closing as a duplicate of #12. |
| to assign | призначити | The bug is assigned to Oleh. |
| fix / patch | виправлення | The fix is in PR #57. |

### Словник: Git, CI і робота в команді

| EN | UA | Приклад |
|---|---|---|
| repository (repo) | репозиторій | Clone the repo. |
| commit | коміт | Commit your changes with a clear message. |
| branch / to merge | гілка / злити | Merge the branch into main. |
| merge conflict | конфлікт злиття | Resolve the merge conflict. |
| pull request (PR) / merge request | запит на злиття | I opened a PR for the fix. |
| code review / reviewer | перегляд коду / рецензент | The reviewer requested changes. |
| to approve | схвалити | The PR was approved. |
| to revert | відкотити | Revert the commit that broke the build. |
| tag / release | тег / реліз | Tag the release v1.0.0. |
| build | збірка | The build is broken. |
| pipeline / workflow | конвеєр CI | The pipeline failed at the test stage. |
| artifact | артефакт | Download the firmware artifact. |
| warning / error | попередження / помилка | Treat warnings as errors. |
| to deploy | розгорнути | Deploy the new version to the server. |
| backlog / sprint | список задач / спринт | It's in the backlog for the next sprint. |
| deadline / estimate | термін / оцінка | My estimate is two days. |
| blocker / blocked by | блокер / заблоковано | I'm blocked by the missing hardware. |
| stand-up | щоденна коротка зустріч | I'll mention it at the stand-up. |
| requirement / spec | вимога / специфікація | It doesn't meet the requirement. |
| to refactor | переписати без зміни поведінки | I refactored the parser. |

### Як читати datasheet

**Datasheet** — документ виробника на мікросхему. Його не читають від початку до кінця — у ньому **шукають**.
Типова структура:

| Розділ | Що там | Коли відкривати |
|---|---|---|
| **Features** / Overview | перша сторінка: головні характеристики | вибрати чип |
| **Pin description** / **Pinout** | малюнок корпусу і таблиця виводів: номер, назва, функції | підключити, розвести плату |
| **Absolute maximum ratings** | межі, перевищення яких **пошкоджує** чип | ніколи не підходити близько |
| **Electrical characteristics** / Operating conditions | робоча напруга, струм, рівні логіки, таймінги (min / typ / max) | живлення, сумісність 3.3 В / 5 В |
| **Functional description** | як працює, режими | налаштування |
| **Register map** / Memory map | адреси регістрів, бітові поля, значення після скидання (reset value) | писати драйвер |
| **Interface** (I2C, SPI) | адреса на шині, діаграми обміну | зв'язок з МК |
| **Package information** | розміри корпусу | розробка плати |
| **Revision history** / Errata | зміни документа / відомі помилки чипа | коли «все правильно, а не працює» |

**BMP280 (датчик тиску, Bosch)** — шукаємо, що потрібно для [теми 3](../tema-3-embedded/10_datchyky.md):

- *Pin description / Interface*: I2C-адреса `0x76` або `0x77` — залежить від виводу **SDO** (до GND чи до VDDIO).
- *Electrical characteristics*: напруга живлення VDD 1.71–3.6 В — тобто живити від 5 В напряму не можна.
- *Memory map*: регістр `id` за адресою `0xD0` повертає `0x58` — перша перевірка «чи бачу я датчик»;
  калібрувальні коефіцієнти `calib00..calib25` з `0x88`; `ctrl_meas` (`0xF4`) — режим і oversampling;
  дані тиску з `0xF7`, температури з `0xFA`.
- Формули компенсації — у розділі про обчислення тиску і температури (готовий код від виробника).

**STM32**: у ST документація розділена. **Datasheet** конкретного чипа (наприклад, STM32F446xx) — pinout,
альтернативні функції виводів (таблиця *Alternate function mapping*: яка ніжка може бути UART2_TX),
electrical characteristics. **Reference manual** (для F446 — RM0390) — тисячі сторінок про периферію і
регістри: розділ GPIO → *GPIO registers* → `GPIOx_MODER`, `GPIOx_ODR` з описом кожного біта. Ще є
**Errata sheet** — відомі апаратні помилки чипа з обхідними шляхами.

Ключові слова для пошуку (Ctrl+F): `absolute maximum`, `typ`, `reset value`, `address`, `bit`, `R/W`
(read/write), `reserved` (не чіпати!), `must be kept at reset value`.

### Шаблонні фрази

**Баг-репорт** (див. [урок 8](08_bag_trekinh.md)):

| Фраза | Значення |
|---|---|
| *Steps to reproduce: 1. ... 2. ...* | кроки відтворення |
| *Expected result: ... / Actual result: ...* | очікувано / фактично |
| *Reproducible: always / intermittently (about 1 in 5 runs)* | частота |
| *Environment: Ubuntu 24.04 (WSL2), rustc 1.100, commit a1b2c3d* | середовище |
| *The issue started after commit ... / since version 1.3* | з якого моменту |
| *Workaround: restarting the service helps.* | обхід |
| *Logs and a capture are attached.* | вкладення |

**Повідомлення коміту** — наказовий спосіб, до ~50 символів у першому рядку, без крапки:

```
Fix battery percent integer division
Add CRC check to telemetry parser
Run clippy with -D warnings in CI
Remove unused GPS debug output

Fixes #12
```

Не *Fixed*, не *Fixing*, не *fix bug*. Перевірка: «If applied, this commit will ___» — *Fix battery percent...*.

**Опис pull request:**

```
## What
Fix battery percent calculation for 3S/4S packs.

## Why
Integer division dropped the fractional volts, so a full pack showed 77%. Fixes #12.

## How tested
- Added regression tests (12.45 V -> 94%, 9.0 V -> 0%).
- Tested on stable and beta, clippy is clean, all tests pass in CI.
```

Корисне в код-рев'ю: *Could you take a look?* / *LGTM* (Looks good to me) / *nit:* (дрібниця) /
*Good catch, fixed.* / *I'd suggest ...* / *Done.* / *Could you clarify why ...?*

**Щоденний стендап** (3 питання, 1 хвилина):

```
Yesterday I fixed the battery percent bug and added regression tests.
Today I'm going to set up CI for the firmware build.
I'm blocked by the missing access to the test bench — could someone help with that?
```

Варіанти: *I'm still working on ...* / *I'll pair with Oleh on ...* / *No blockers.* / *It took longer than expected because ...*

### Співбесіда: типові питання і зразки відповідей

Відповідай за схемою **STAR**: Situation (ситуація) → Task (задача) → Action (що ти зробив) → Result (результат).
Коротко, 1–2 хвилини, з конкретикою.

**Tell me about yourself.** (зразок — підстав свою історію)
> I'm a junior embedded developer. I completed a 420-hour course in Rust and embedded systems, where I worked
> with STM32, sensors over I2C and UART, and ArduPilot in simulation. My final project was an autonomous mission
> in SITL controlled by a Rust program using the mavlink crate, with unit tests running in CI. Before that I served in the army, so I understand how drones
> are used in the field and why reliability matters.

**Tell me about a bug you fixed.**
> *(S)* In our ground station tool, the battery level showed 77% for a fully charged 3S pack.
> *(T)* I had to find the root cause and fix it without breaking anything else.
> *(A)* First I reproduced it with fixed input values and wrote down expected and actual results. Then I
> found that the voltage was converted with integer division, so the fractional part was lost. I rewrote the
> calculation in millivolts, added clamping to 0–100%, and wrote regression tests for edge cases like zero cells.
> *(R)* The values became correct, the tests run in CI on every pull request, and the bug can't come back silently.

**How would you troubleshoot "the ground station can't connect to the drone"?**
> I'd go layer by layer. First, the physical link and interface: is the modem connected, is the interface up?
> Then IP: are both sides in the same subnet, does ping work? Then the transport: is the right port open —
> I'd check with `ss` and capture traffic with tcpdump to see if packets arrive. Finally the application:
> are MAVLink heartbeats coming, and with which system ID? I'd attach the capture to the ticket.

**What is the difference between TCP and UDP?**
> TCP is connection-oriented and reliable: it guarantees delivery and order, but adds latency when packets are
> lost. UDP is connectionless and has no guarantees, but it's simpler and faster, so it's often used for
> telemetry and video, where fresh data matters more than old data.

**Why do you want to work here? / Do you have any questions for us?**
> I want to work on real products where software directly affects safety and reliability. ... /
> What does a typical first month look like for a junior engineer? How is testing on hardware organized?

Якщо не зрозумів питання: *Sorry, could you repeat the question?* / *Do you mean ...?*
Якщо не знаєш: *I haven't worked with it yet, but I would start by ...* — це краще, ніж вигадувати.

### Типові помилки українців

| Неправильно | Правильно | Чому |
|---|---|---|
| actual data (= актуальні дані) | **up-to-date** / current data | *actual* = фактичний, справжній |
| I have a question **to** you | I have a question **for** you | прийменник |
| explain **me** | explain **to me** | explain something to someone |
| discuss **about** the bug | discuss the bug | *discuss* без прийменника |
| depends **of** | depends **on** | прийменник |
| I **am agree** | I agree | *agree* — дієслово |
| informations, advices, equipments | information, advice, equipment | незлічувані |
| firmwares, softwares, hardwares | firmware, software, hardware | незлічувані |
| **since** 3 years | **for** 3 years | *since* + момент (since 2023) |
| make a photo | take a photo | сталий вираз |
| **do** a mistake | **make** a mistake | сталий вираз |
| on the next week | next week | без *on the* |
| responsible **of** | responsible **for** | прийменник |
| control the voltage (= перевірити) | **check** the voltage | *control* = керувати |
| in the end of the file | **at** the end of the file | *at the end of* |
| He work / It work | He works / It works | -s у 3-й особі однини |
| I will send it **after** I **will finish** | I will send it after I **finish** | після *after/when/if* — теперішній час |
| Пропущені артиклі: *I opened PR* | I opened **a** PR / **the** PR | *a* — будь-який, *the* — відомий обом |
| fabric (= фабрика) | factory | *fabric* = тканина |
| accumulator (= акумулятор) | battery | *accumulator* — це регістр/змінна-накопичувач |

## Запусти приклад

Цей урок без коду. «Запусти» мову:

1. Відкрий будь-яку свою програму з теми 1–4 і перепиши **англійською** всі повідомлення комітів за останній
   тиждень у наказовому способі (*Add ...*, *Fix ...*).
2. Відкрий datasheet BMP280 (на сайті Bosch Sensortec) і знайди за 5 хвилин: I2C-адресу, діапазон VDD,
   адресу і значення регістра `id`.
3. Запиши на телефон відповідь на *Tell me about a bug you fixed* (до 2 хвилин) і прослухай.

**Що маєш побачити:** 5–10 коміт-повідомлень за шаблоном; три значення з datasheet (адреса `0x76`/`0x77`,
1.71–3.6 В, `0xD0` → `0x58`); запис, у якому є всі чотири частини STAR.

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Перекладати дослівно з української | незрозумілі або смішні фрази (*actual data*) | вчити готові фрази, таблиця вище |
| Довгі заплутані речення в тікетах | читач не розуміє, що сталося | коротко: одна думка — одне речення |
| Боятися помилитися і мовчати на стендапі | команда не знає, що в тебе блокер | простих фраз досить: *I'm blocked by ...* |
| Читати datasheet підряд | годинами без результату | Ctrl+F за ключовими словами, таблиця розділів |
| Плутати *typ* і *max* у характеристиках | схема працює «на столі», але не в морозі | розраховувати за min/max, не за typ |
| Вигадувати відповідь на співбесіді | недовіра | *I don't know yet, but I would ...* |

## Вправи

| № | Що зробити | Складність |
|---|---|---|
| 1 | Виберіть 30 термінів зі словника, яких не знали; зробіть картки (EN з одного боку, UA і приклад — з іншого), повторюйте 5 хв щодня | ★ |
| 2 | Перекладіть англійською свій баг-репорт з [уроку 8](08_bag_trekinh.md) за шаблоном *Steps / Expected / Actual / Environment* | ★★ |
| 3 | Напишіть англійською опис pull request для виправлення з уроку 8 (*What / Why / How tested*) | ★★ |
| 4 | За datasheet BMP280 знайдіть: I2C-адреси, діапазон напруги, адресу регістрів `id` і `ctrl_meas`; за reference manual STM32 (RM0390) — призначення регістра `GPIOx_ODR` | ★★ |
| 5 | Підготуйте і проговоріть уголос відповіді на 4 питання співбесіди з уроку (STAR, до 2 хв кожна) | ★★★ |
| 6 | Тиждень проводьте свій «стендап» англійською (3 речення в нотатках щодня) | ★★ |
| 7 | Самоперевірка: перекладіть 10 речень нижче, потім звірте з відповідями | ★★ |

## Перевір себе

Перекладіть англійською, потім відкрийте відповідь. Варіанти, близькі за змістом, — теж правильні.

1. Я не можу відтворити цю помилку в симуляторі.
   <details><summary>Відповідь</summary>I can't reproduce this bug in the simulator.</details>
2. Очікуваний результат: 94%. Фактичний результат: 77%.
   <details><summary>Відповідь</summary>Expected result: 94%. Actual result: 77%.</details>
3. Першопричина — ціле ділення в функції перерахунку напруги.
   <details><summary>Відповідь</summary>The root cause is integer division in the voltage conversion function.</details>
4. Обидва вузли мають бути в одній підмережі.
   <details><summary>Відповідь</summary>Both hosts must be in the same subnet.</details>
5. Я зняв трафік на інтерфейсі loopback і приклав файл .pcap.
   <details><summary>Відповідь</summary>I captured the traffic on the loopback interface and attached the .pcap file.</details>
6. Збірка впала на етапі тестів після мого коміту.
   <details><summary>Відповідь</summary>The build failed at the test stage after my commit.</details>
7. Сервіс телеметрії не стартує після перезавантаження; у журналі — «Permission denied».
   <details><summary>Відповідь</summary>The telemetry service doesn't start after a reboot; the journal shows "Permission denied".</details>
8. Вчора я додав перевірку CRC, сьогодні налаштую CI. Мене блокує відсутність доступу до стенда.
   <details><summary>Відповідь</summary>Yesterday I added a CRC check, today I'll set up CI. I'm blocked by the lack of access to the test bench.</details>
9. Згідно з datasheet, напруга живлення не повинна перевищувати 3.6 В.
   <details><summary>Відповідь</summary>According to the datasheet, the supply voltage must not exceed 3.6 V.</details>
10. Дрон не перейшов у режим RTL після порушення геозони.
    <details><summary>Відповідь</summary>The drone didn't switch to RTL mode after the geofence breach.</details>

## Коротко

- Робочий мінімум — словник за темами + готові фрази, а не граматика.
- Datasheet не читають підряд: pinout, electrical characteristics (min/typ/max), register map, errata — і Ctrl+F.
- Баг-репорт: *Steps / Expected / Actual / Environment*; коміт: наказовий спосіб (*Fix ...*); PR: *What / Why / How tested*.
- Стендап: *Yesterday I... Today I'll... I'm blocked by...*; співбесіда — STAR з конкретикою.
- Стережись «фальшивих друзів» (*actual*, *control*, *fabric*, *accumulator*) і незлічуваних (*information*, *firmware*).
