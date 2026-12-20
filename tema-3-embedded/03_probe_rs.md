# Урок 3. Cargo і probe-rs: крос-компіляція, логи defmt, перша прошивка

> Тема 3 · аудиторія 2 год · самостійно 3 год

## Що вивчимо

- Встановимо ціль `thumbv7em-none-eabihf` і `probe-rs` на Windows, macOS і Linux (і розберемося з WSL).
- Розберемо проєкт прошивки: `Cargo.toml`, `.cargo/config.toml`, `src/lib.rs`, `examples/`.
- Зрозуміємо обов'язкові деталі будь-якої Rust-прошивки: `#![no_std]`, `#![no_main]`, точка входу,
  обробник паніки, скрипт лінкера `link.x`.
- Налаштуємо тактування 84 МГц і час `embassy-time`.
- Виведемо логи через `defmt` і побачимо першу прошивку: блимання світлодіодом і повідомлення.

## Навіщо це дрону / embedded-розробнику

Збірка прошивки — це крос-компіляція: компілятор працює на ПК, а код виконуватиметься на
ARM-процесорі плати. `rustup` встановлює стандартну бібліотеку `core` для ARM, Cargo завантажує
`embassy-stm32` з crates.io, а `probe-rs` прошиває плату і показує логи. Те, що ми сьогодні
налаштовуємо (ціль збірки, тактування, системний час, логи), є в КОЖНІЙ прошивці STM32 — і в
польотному контролері теж. Логи — головний інструмент налагодження: так само на стенді читають логи
автопілота.

## Теорія

### Інструменти

| Що | Команда | Що робить |
|---|---|---|
| `rustup` | `rustup target add thumbv7em-none-eabihf` | один раз: `core` для Cortex-M4F з апаратним float |
| Cargo | `cargo build --release --example lesson03_blinky` | компілює прошивку |
| Cargo + probe-rs | `cargo run --release --example lesson03_blinky` | компілює, записує у Flash і показує логи `defmt` |
| probe-rs | `probe-rs list` | які програматори (ST-LINK) підключені |
| Cargo | `cargo clean` | видаляє зібрані файли (`target/`) |

Ціль `thumbv7em-none-eabihf` читається так: набір інструкцій Thumb, ядро ARMv7E-M (Cortex-M4/M7),
`none` — без операційної системи, `eabihf` — дробові числа в регістрах FPU. Перша збірка завантажує
крейти з crates.io і компілює embassy — потрібен інтернет і кілька хвилин.

### Встановлення

1. Rust уже встановлений з [теми 1](../tema-1-rust/02_linux_i_terminal.md). Додай ціль:

   ```bash
   rustup target add thumbv7em-none-eabihf
   ```

2. Встанови `probe-rs` (інсталятор з офіційного сайту https://probe.rs):

   ```bash
   curl --proto '=https' --tlsv1.2 -LsSf https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh
   ```

   На Windows — у PowerShell: `irm https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.ps1 | iex`.
3. Підключи Nucleo і перевір: `probe-rs list` має показати `STLink V2-1`.
4. У VS Code вистачить rust-analyzer з теми 1. Щоб він не сварився на `no_std`, відкривай саме папку
   `tema-3-embedded/code/firmware` — там лежить `.cargo/config.toml` з потрібною ціллю.

| Система | Що зробити додатково |
|---|---|
| **macOS** | Нічого. Віртуальний COM-порт плати — `/dev/cu.usbmodemXXXX`. |
| **Linux** | Правила udev і група dialout (див. нижче). Порт — `/dev/ttyACM0`. |
| **Windows** | Див. розділ «WSL — важливий нюанс». Порт — `COM3`, `COM5`... |

**Linux: доступ до USB без sudo.** Без цього `probe-rs` падає з помилкою доступу:

```bash
curl -fsSL https://probe.rs/files/69-probe-rs.rules | sudo tee /etc/udev/rules.d/69-probe-rs.rules
sudo udevadm control --reload-rules
sudo udevadm trigger
sudo usermod -a -G dialout $USER     # доступ до /dev/ttyACM0 (UART, урок 9)
```

Після `usermod` **вийди з сеансу і зайди знову**, інакше група не застосується. Перевірка: `groups`.

### WSL — важливий нюанс

У темах 1–2 ти працював у WSL. Але **WSL за замовчуванням не бачить USB-пристроїв**.

**Шлях А (рекомендуємо): Rust і probe-rs у самій Windows.** Встанови `rustup` для Windows
(https://rustup.rs, потрібні Visual Studio Build Tools), ціль `thumbv7em-none-eabihf` і `probe-rs` з
PowerShell. Скопіюй репозиторій курсу в папку Windows (наприклад `C:\Users\<ім'я>\embedded-dev-c` —
збірка з `\\wsl$\...` повільна) і запускай `cargo run` звідти. Якщо Windows не бачить плату — встанови
драйвер ST-LINK (STSW-LINK009 з st.com). Вправи `exercises.rs` і далі збираєш у WSL через `rustc`.

**Шлях Б: прокинути USB у WSL через usbipd-win.** PowerShell від адміністратора (один раз):

```powershell
winget install --interactive --exact dorssel.usbipd-win
usbipd list                          # знайди "ST-Link Debug..." і його BUSID, наприклад 2-3
usbipd bind --busid 2-3
```

Після кожного підключення плати: `usbipd attach --wsl --busid 2-3`. У WSL перевір `lsusb` і
`probe-rs list`, далі — ті самі udev-правила і група dialout, що й для Linux.

### Структура проєкту прошивки

Усі прошивки теми — в одному Cargo-проєкті, як у прикладах самого embassy:

```
code/firmware/
├── Cargo.toml                    <- залежності: embassy-stm32, embassy-time, defmt...
├── Cargo.lock                    <- точні версії крейтів (комітимо: прошивка має збиратися однаково)
├── .cargo/config.toml            <- ціль збірки, runner probe-rs, скрипти лінкера
├── src/
│   ├── lib.rs                    <- спільний код усіх уроків
│   └── board.rs                  <- обв'язка плати: тактування 84 МГц
├── examples/
│   ├── lesson02_info.rs          <- прошивка уроку 2
│   ├── lesson03_blinky.rs        <- прошивка цього уроку
│   └── ...                       <- по одній на урок
└── target/                       <- створюється автоматично: зібрані файли, НЕ додавай у Git
```

Кожен файл у `examples/` — окрема прошивка зі своїм `main`; усі вони користуються `src/lib.rs`.
Залежності збираються один раз на всі уроки.

```toml
# Cargo.toml (скорочено)
[dependencies]
embassy-stm32 = { version = "0.6", features = ["stm32f446re", "time-driver-any", "memory-x", "exti", "defmt"] }
embassy-executor = { version = "0.10", features = ["platform-cortex-m", "executor-thread", "defmt"] }
embassy-time = { version = "0.5", features = ["tick-hz-32_768", "defmt-timestamp-uptime"] }
defmt = "1"
defmt-rtt = "1"
panic-probe = { version = "1", features = ["print-defmt"] }
```

Фіча `stm32f446re` каже embassy, який саме чип у нас: від неї залежать назви пінів, таблиця
переривань і розміри пам'яті (`memory-x` — згенерувати опис Flash і RAM, [урок 11](11_pamyat.md)).
`time-driver-any` — дозволити embassy взяти будь-який вільний таймер для системного часу.

### Обов'язкова деталь 1: `.cargo/config.toml`

```toml
[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F446RETx"     # що робить cargo run: прошити і показати логи
rustflags = ["-C", "link-arg=--nmagic", "-C", "link-arg=-Tlink.x", "-C", "link-arg=-Tdefmt.x"]

[build]
target = "thumbv7em-none-eabihf"                  # cargo build у цій папці збирає для ARM

[env]
DEFMT_LOG = "info"                                # рівень логів: trace, debug, info, warn, error
```

Без `[build] target` Cargo збиратиме для твого ПК і впаде на першому ж рядку embassy. `link.x` —
скрипт лінкера з крейта `cortex-m-rt`: таблиця векторів переривань на початку Flash, стек наприкінці
RAM. `defmt.x` — розділ для рядків логів. Забудеш `-Tlink.x` — лінкер попередить
`rust-lld: cannot find entry symbol _start; not setting start address`, а прошивка не стартує.

### Обов'язкова деталь 2: `no_std`, точка входу, паніка

```rust
#![no_std]                                   // без std: немає ОС, файлів, потоків
#![no_main]                                  // звичайного main немає: точку входу дає макрос нижче

use {defmt_rtt as _, panic_probe as _};      // куди йдуть логи і що робити при паніці

#[embassy_executor::main]                    // або #[cortex_m_rt::entry] fn main() -> !
async fn main(_spawner: Spawner) { ... }
```

`use defmt_rtt as _` нічого не імпортує в код, але підключає крейт, який передає логи через
ST-LINK. Забудеш — лінкер не знайде функцій виводу:

```
rust-lld: error: undefined symbol: _defmt_write
rust-lld: error: undefined symbol: _defmt_release
rust-lld: error: undefined symbol: _defmt_acquire
```

`panic_probe` визначає `#[panic_handler]` — що робити, коли програма панікує (вихід за межі масиву,
`unwrap()` на `None`): надрукувати повідомлення через `defmt` і зупинитися. Без нього —
``error: `#[panic_handler]` function required, but not found``. На ПК паніку обробляє `std`, а тут — ти.

`#[embassy_executor::main]` робить з `async fn main` точку входу і запускає виконавця (executor) з
[теми 1, урок 18](../tema-1-rust/18_async.md): той самий цикл «опитай футури — засни до переривання»,
тільки справжній. `#[cortex_m_rt::entry]` — простіший варіант без async (так написаний урок 2).

### Обов'язкова деталь 3: тактування

```rust
let p = board::init();   // src/board.rs: embassy_stm32::init(board::config())
```

Після скидання STM32F446 працює від внутрішнього RC-генератора **HSI 16 МГц**. Щоб іти швидше,
вмикаємо **PLL** — помножувач частоти:

```
HSI 16 МГц ──/M=8──► 2 МГц ──×N=168──► 336 МГц (VCO) ──/P=4──► SYSCLK 84 МГц
                                                          └/Q=7──► 48 МГц (USB, не використовуємо)
SYSCLK 84 МГц ──► AHB /1 = 84 МГц (ядро, пам'ять, GPIO)
              ├─► APB1 /2 = 42 МГц (USART2, I2C1, TIM2..TIM7; максимум 45 МГц) — таймери APB1 отримують ×2 = 84 МГц
              └─► APB2 /1 = 84 МГц (USART1, SPI1, ADC1, TIM1)
```

**Чому 84, а не 180 МГц?** 180 МГц — максимум F446, але для нього треба режим Over-Drive, 5 тактів
очікування Flash і точне налаштування шин, а Nucleo без кварцу (HSE) тактується від HSI з похибкою ~1 %.
84 МГц — просто, з запасом, і всі «круглі» числа виходять легко: таймер 84 МГц / 84 = рівно 1 МГц
(1 тік = 1 мкс, [урок 5](05_taimery_shim.md)). Для навчання і для телеметрійного модуля цього більш ніж
досить. Як порахувати свої M, N, P — вправа 2.

У `board::config()` ці числа записані в структуру `embassy_stm32::Config`:

```rust
config.rcc.pll_src = PllSource::HSI;
config.rcc.pll = Some(Pll {
    prediv: PllPreDiv::DIV8,        // M
    mul: PllMul::MUL168,            // N
    divp: Some(PllPDiv::DIV4),      // P -> SYSCLK
    divq: Some(PllQDiv::DIV7),      // Q -> 48 МГц
    divr: None,
});
config.rcc.sys = Sysclk::PLL1_P;
config.rcc.apb1_pre = APBPrescaler::DIV2;
```

`embassy_stm32::init` сам вмикає PLL, чекає, поки він стабілізується, ставить такти очікування Flash
і перемикає ядро. Помилитися в M/N/P так, щоб вийти за межі чипа, embassy не дасть — зупиниться
з панікою ще на старті, і `panic_probe` надрукує причину.

### Обов'язкова деталь 4: час — `embassy-time`

У C-прошивках час рахує **SysTick** — 24-бітний таймер у ядрі Cortex-M, що щомілісекунди
збільшує лічильник (`HAL_GetTick()`, `millis()` в Arduino). Embassy бере для часу апаратний таймер
мікроконтролера (фіча `time-driver-any`) і рахує з частотою 32 768 Гц (`tick-hz-32_768`):

| Що | Як у коді | Аналог |
|---|---|---|
| Час від старту | `Instant::now()`, `.as_millis()`, `.as_secs()` | `HAL_GetTick()`, `millis()` |
| Скільки минуло | `start.elapsed()` | `HAL_GetTick() - start` |
| Заснути | `Timer::after_millis(500).await` | `HAL_Delay(500)`, `delay()` |

Різниця з `HAL_Delay` принципова: `Timer::after_millis(500).await` не крутить порожній цикл, а
**віддає процесор** — виконавець може тим часом виконувати інші задачі або заснути до переривання
таймера ([урок 12](12_embassy_zadachi.md)). Таймер embassy ти не налаштовуєш руками — достатньо
`board::init()`.

### Обов'язкова деталь 5: логи `defmt`

На МК немає екрана, тому `println!` з `std` тут немає. Його місце займає `defmt` («deferred
formatting» — відкладене форматування):

```rust
info!("Блимання #{}, час роботи, с: {}", counter, secs);
warn!("Напруга низька: {} мВ", mv);
defmt::error!("Датчик не відповідає");
```

Хитрість `defmt`: рядок формату не потрапляє у Flash і не форматується на МК. У прошивку записується
лише номер рядка і сирі байти аргументів, а текст і форматування робить `probe-rs` на ПК — він бере
рядки з ELF-файлу прошивки. Тому лог займає кілька байтів і мікросекунди, а не кілобайти і мілісекунди,
як `printf` через UART. Байти йдуть через **RTT** (Real-Time Transfer) — буфер у RAM, який ST-LINK
читає по SWD, поки ядро працює. Окремий UART для логів не потрібен.

Рівень логів задає `DEFMT_LOG` у `.cargo/config.toml`: з `info` рядки `debug!` і `trace!` не
потрапляють у прошивку взагалі. Дробові числа (`f32`) `defmt` друкує без додаткових налаштувань.

`defmt` працює лише з підключеним програматором. Якщо дані мають іти на інший пристрій (на ПК без
`probe-rs`, на радіомодем), пишуть у справжній UART — [урок 9](09_protokoly_uart_i2c_spi.md).

### GPIO у двох рядках (детально — урок 4)

```rust
let mut led = Output::new(p.PA5, Level::Low, Speed::Low);   // PA5 — вихід, спершу LOW
led.set_high();                                              // LD2 світиться
led.set_low();                                               // LD2 згас
```

### Альтернативи: STM32CubeMX, C HAL, інші Rust-фреймворки

ST має безкоштовні програми: **STM32CubeMX** — графічний конфігуратор (клікаєш піни, тактування,
периферію — він генерує проєкт на C з бібліотекою ST HAL) і **STM32CubeIDE** — середовище на основі
Eclipse. Це стандарт у C-світі, і дерево тактування в CubeMX — найкращий спосіб перевірити свої
M/N/P, навіть якщо прошивку пишеш на Rust. Для C-проєктів поширений і PlatformIO.

У Rust поряд з embassy є **RTIC** (фреймворк задач на перериваннях, [урок 12](12_embassy_zadachi.md))
і класичний HAL `stm32f4xx-hal` без async. Готові шаблони проєктів дає `cargo generate`
(наприклад, `knurling-rs/app-template`). Наш основний шлях — embassy: однаковий на всіх ОС, легко
лягає в Git і CI, підтримує сотні чипів STM32 і nRF, RP2040, ESP32.

## Запусти приклад

Підключи Nucleo і в терміналі:

```bash
cd tema-3-embedded/code/firmware
cargo run --release --example lesson03_blinky     # вийти — Ctrl+C
```

**Що маєш побачити** (очікуваний вивід: на платі ми його не запускали, формат рядків `probe-rs`
може трохи відрізнятися): спершу `probe-rs` прошиває плату (`Erasing ✔`, `Programming ✔`),
індикатор LD1 блимає. Потім LD2 блимає раз на секунду, а в терміналі:

```
0.000000 [INFO ] Привіт! Nucleo-F446RE на зв'язку. SYSCLK = 84000000 Гц
1.000000 [INFO ] Блимання #1, час роботи, с: 1
2.000000 [INFO ] Блимання #2, час роботи, с: 2
3.000000 [INFO ] Блимання #3, час роботи, с: 3
```

Натисни чорну кнопку RESET (B2) — лічильник почнеться з #1 знову. Розмір прошивки покаже
`llvm-size` (з пакета `llvm`) або `cargo size` (`cargo install cargo-binutils`): близько 10 КБ коду —
2 % Flash.

Вправи на ПК:

```bash
cd tema-3-embedded/code/lesson03
rustc --edition 2024 exercises.rs && ./exercises
```

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Не встановлена ціль | ``error[E0463]: can't find crate for `core` `` | `rustup target add thumbv7em-none-eabihf` |
| Забули `use defmt_rtt as _;` | `undefined symbol: _defmt_write` під час лінкування | Додай рядок у кожну прошивку |
| Забули `panic_probe` | ``error: `#[panic_handler]` function required, but not found`` | `use panic_probe as _;` |
| Немає `-Tlink.x` у `rustflags` | `cannot find entry symbol _start`, плата не стартує | Скопіюй `.cargo/config.toml` курсу |
| `cargo build` з іншої папки, ніж `code/firmware` | Cargo не бачить `.cargo/config.toml` і збирає для ПК | Запускай з папки проєкту |
| Linux: `Permission denied` / `Probe could not be opened` | `probe-rs` не бачить плату | udev-правила, група dialout, перелогінитися |
| Відкрили в VS Code корінь репозиторію | rust-analyzer показує помилки `no_std` | Відкривай папку `code/firmware` |

## Вправи

Файл: `code/lesson03/exercises.rs` (на ПК, без плати). Додатково на платі: зміни період блимання
на 100 мс і виводь ще й `Instant::now().as_millis()`; потім заміни `DEFMT_LOG = "info"` на `"warn"` і
подивись, що станеться з логами (і поверни назад).

| № | Що зробити | Складність |
|---|---|---|
| 1 | Прочитати значення ключа з рядка `.cargo/config.toml` | ★★ |
| 2 | Порахувати SYSCLK з PLL (M, N, P) з перевіркою обмежень F446 | ★★ |
| 3 | Скільки байтів за секунду передає UART | ★ |
| 4 | Скільки часу займе передача рядка (стільки «висить» `blocking_write`) | ★★ |
| 5 | Перетворити мілісекунди від старту в «гг:хх:сс» | ★★★ |

## Перевір себе

1. Що станеться, якщо забути `[build] target` у `.cargo/config.toml`?
<details><summary>Відповідь</summary>Cargo збиратиме прошивку для ПК (x86_64), де немає ні регістрів STM32, ні `cortex-m-rt`, — збірка впаде з помилками в embassy. Ціль можна передати й вручну: `cargo build --target thumbv7em-none-eabihf`.</details>

2. Чому `defmt` швидший і менший за `printf` через UART?
<details><summary>Відповідь</summary>Рядок формату не зберігається на МК і не форматується там: у прошивку записується номер рядка і сирі байти аргументів, а текст збирає `probe-rs` на ПК з ELF-файлу. Передача йде через RTT-буфер у RAM, який ST-LINK читає без участі ядра.</details>

3. Яку частоту отримує TIM2, якщо HCLK = 84 МГц, а APB1 ділить на 2?
<details><summary>Відповідь</summary>84 МГц: шина APB1 працює на 42 МГц, але якщо подільник APB не 1, таймери на ній отримують подвоєну частоту.</details>

4. Чим `Timer::after_millis(500).await` відрізняється від `HAL_Delay(500)`?
<details><summary>Відповідь</summary>`HAL_Delay` крутить порожній цикл і займає процесор. `.await` повертає керування виконавцю: той може виконувати інші задачі або заснути, а таймер розбудить задачу через 500 мс.</details>

5. Скільки часу займе передача рядка зі 100 символів через UART на 115200 бод?
<details><summary>Відповідь</summary>100 * 10 біт / 115200 ≈ 8.7 мс, і весь цей час `blocking_write` блокує програму. Тому в польотному коді не друкують зайвого, а логи пишуть через `defmt`.</details>

## Коротко

- Прошивка = Cargo-проєкт з ціллю `thumbv7em-none-eabihf`; `cargo run` через `probe-rs` прошиває і показує логи.
- Кожна прошивка: `#![no_std]`, `#![no_main]`, точка входу (`#[embassy_executor::main]`), `defmt_rtt`, `panic_probe`, `-Tlink.x`.
- Тактування курсу: HSI 16 МГц → PLL → 84 МГц; APB1 42 МГц (таймери 84), APB2 84 МГц — у `board::config()`.
- Час — `embassy-time`: `Instant::now()`, `Timer::after_millis(..).await` віддає процесор, а не крутить цикл.
- Логи — `defmt` через RTT: швидко, мало байтів, форматування на ПК.
