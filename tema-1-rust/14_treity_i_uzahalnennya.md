# Урок 14. Трейти і узагальнення

> Тема 1 · аудиторія 5 год · самостійно 7 год

## Що вивчимо

- **трейт** — опис того, що вміє тип: оголошення, реалізація, методи за замовчуванням;
- узагальнені (generic) функції і структури: `fn f<T: Trait>`, `impl Trait`, `where`;
- статична і динамічна диспетчеризація: `T: Trait` проти `dyn Trait`;
- стандартні трейти: `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`, `PartialOrd`, `Default`,
  `From`/`Into`, `FromStr`, перевантаження операторів (`Add`, `Mul`);
- асоційовані типи і const generics `[T; N]` — структури фіксованого розміру без купи;
- шаблон `embedded-hal`: драйвер, який не знає, на якому залізі працює.

## Навіщо це дрону / embedded-розробнику

Барометр BMP280 можна під'єднати по I2C або SPI, до STM32 чи до Raspberry Pi. Не хочеться писати
чотири драйвери. У C це розв'язують структурою з вказівниками на функції — громіздко і без
перевірок. У Rust — **трейтами**: крейт `embedded-hal` описує, що вміє будь-яка шина I2C
(`trait I2c`) чи будь-який вивід (`trait OutputPin`), а драйвер датчика пишеться один раз для
"будь-якого типу, що реалізує `I2c`". Виробники плат реалізують трейти для свого заліза — і всі
драйвери з crates.io працюють на їхніх платах.

Те саме дає тестування без заліза: замість справжнього виводу підставляєш "фальшивий"
(mock), що запам'ятовує перемикання, — і перевіряєш драйвер на ПК через `cargo test`.

## Теорія

### Що таке трейт

**Трейт** (trait, "риса") — набір методів, які тип зобов'язується мати. Аналогія: посадова
інструкція "оператор БПЛА має вміти злітати, сідати, доповідати". Хто саме її виконує — неважливо,
головне — вміє.

```rust
trait Sensor {
    fn name(&self) -> &str;                          // лише сигнатура
    fn read(&mut self) -> Result<f32, SensorError>;

    fn read_or(&mut self, fallback: f32) -> f32 {    // метод за замовчуванням - з тілом
        self.read().unwrap_or(fallback)
    }
}
```

**Реалізація** трейту для типу:

```rust
struct Barometer { pressure_hpa: f32 }

impl Sensor for Barometer {
    fn name(&self) -> &str { "барометр" }
    fn read(&mut self) -> Result<f32, SensorError> { Ok(self.pressure_hpa) }
    // read_or не пишемо - береться за замовчуванням
}

let mut b = Barometer { pressure_hpa: 1013.0 };
b.read_or(0.0);       // працює
```

- Треба реалізувати **всі** методи без тіла, інакше: ``not all trait items implemented, missing: `read` ``.
- Метод за замовчуванням можна перевизначити у своїй реалізації.
- Щоб викликати метод трейту, трейт має бути в області видимості (`use шлях::Трейт;`). Тому в
  уроках 8 і 11 ми писали `use std::fmt::Write;` — щоб у `String` з'явився `write!`.

Трейт — це як "інтерфейс" у Java чи C#, але реалізувати його можна і для чужих типів: свій трейт
для `f32` чи `Vec`. Обмеження (правило сироти, orphan rule): або трейт, або тип мають бути твоїми —
реалізувати чужий трейт для чужого типу не можна.

### Узагальнені функції

Як написати функцію, яка рахує середнє з **будь-якого** датчика?

```rust
fn average_of<S: Sensor>(sensor: &mut S, samples: u32) -> Option<f32> {
    let mut sum = 0.0;
    for _ in 0..samples {
        sum += sensor.read().ok()?;
    }
    Some(sum / samples as f32)
}

average_of(&mut barometer, 10);
average_of(&mut gps, 10);
```

`<S: Sensor>` — **параметр типу** з **обмеженням** (trait bound): "S — будь-який тип, що реалізує
`Sensor`". Усередині можна викликати лише те, що гарантує трейт. Без обмеження компілятор не дасть
нічого зробити зі значенням:

```rust
fn max_of<T>(items: &[T]) -> Option<T> {
    ... if v > m { ... }     // ПОМИЛКА: binary operation `>` cannot be applied to type `T`
}
fn max_of<T: PartialOrd + Copy>(items: &[T]) -> Option<T> { ... }   // OK
```

`+` — кілька обмежень одразу. Довгі обмеження виносять у `where`:

```rust
fn log_all<T, W>(items: &[T], out: &mut W)
where
    T: std::fmt::Display,
    W: std::fmt::Write,
{ ... }
```

Коротка форма для параметрів — `impl Trait`: `fn average_of(sensor: &mut impl Sensor, ...)` означає
те саме, що `<S: Sensor>`.

### Узагальнені структури і const generics

Структура теж може мати параметри типу — так влаштовані `Vec<T>`, `Option<T>`, `Result<T, E>`:

```rust
struct Blinker<P: OutputPin> {
    pin: P,
}

impl<P: OutputPin> Blinker<P> {
    fn blink(&mut self, n: u32) { ... }
}
```

А параметром може бути і **число**, відоме під час компіляції, — це **const generics**:

```rust
struct MovingAverage<const N: usize> {
    buf: [f32; N],
    len: usize,
    next: usize,
}

let mut avg3 = MovingAverage::<3>::new();      // буфер на 3 значення
let mut avg64 = MovingAverage::<64>::new();    // на 64 - інший тип, той самий код
```

Розмір відомий під час компіляції, тож усе живе на стеку чи в `static`, без купи. Саме так влаштовані
`heapless::Vec<T, N>` і `heapless::String<N>` з уроків 8 і 10.

### Мономорфізація: ціна узагальнень

Узагальнений код **нічого не коштує під час роботи**. Для кожного конкретного типу компілятор
генерує окрему копію функції — `average_of::<Barometer>`, `average_of::<Gps>` — і оптимізує її так,
ніби ти написав її вручну. Це називається **мономорфізація** і **статична диспетчеризація**:
який метод викликати, відомо ще під час компіляції.

Ціна — розмір коду: кожна копія займає місце у флеші. Для прошивки на 512 КБ це іноді важливо.

### dyn Trait: динамічна диспетчеризація

Що як треба зберігати **різні** типи в одному списку? `Vec<T>` вміщує лише один тип. Тоді
використовують **трейт-об'єкт** `dyn Trait`:

```rust
let mut sensors: Vec<Box<dyn Sensor>> = vec![
    Box::new(Barometer { pressure_hpa: 1000.0 }),
    Box::new(BrokenGps),
];
for s in sensors.iter_mut() {
    println!("{}", s.read_or(-1.0));
}
```

`dyn Sensor` — "якийсь тип, що реалізує `Sensor`, конкретний стане відомий лише під час роботи".
Його розмір невідомий, тому він завжди за вказівником: `&dyn Sensor`, `&mut dyn Sensor` або
`Box<dyn Sensor>`. Виклик іде через **таблицю віртуальних методів** (vtable) — як вказівники на
функції в C.

| | `T: Trait` (статично) | `dyn Trait` (динамічно) |
|---|---|---|
| Який метод — відомо | під час компіляції | під час роботи |
| Швидкість | повна, вбудовування функцій | один непрямий виклик |
| Розмір коду | копія на кожен тип | одна копія |
| Різні типи в одному списку | ні | так |
| Потрібна купа | ні | для `Box<dyn>` — так; `&dyn` — ні |

У прошивках частіше статично; `&dyn` — коли треба список різнотипних об'єктів без купи.
Не кожен трейт можна зробити `dyn`: наприклад, з методом `fn new() -> Self` компілятор скаже
``the trait `S` is not dyn compatible``.

### Стандартні трейти

Багато можливостей мови — це трейти зі стандартної бібліотеки:

| Трейт | Що дає | Як отримати |
|---|---|---|
| `Debug` | `{:?}` | `#[derive(Debug)]` |
| `Display` | `{}`, `.to_string()` | лише вручну (урок 11) |
| `Clone` / `Copy` | `.clone()` / неявна копія | `derive` |
| `PartialEq` / `Eq` | `==`, `!=` | `derive` |
| `PartialOrd` / `Ord` | `<`, `>`, `.max()`, сортування | `derive` (порівняння полів по черзі) |
| `Default` | `T::default()` | `derive` або вручну |
| `Hash` | ключ у `HashMap` | `derive` |
| `From<T>` / `Into<T>` | перетворення типів, `?` для помилок | вручну |
| `FromStr` | `"...".parse::<T>()` | вручну |
| `Add`, `Sub`, `Mul`, `Neg`... | оператори `+`, `-`, `*` | вручну (`std::ops`) |
| `Iterator` | `for x in ...`, `.map()`, `.sum()` | вручну ([урок 15](15_zamykannya_i_iteratory.md)) |
| `Drop` | прибирання (урок 10) | вручну |

`Partial` у `PartialEq` і `PartialOrd` — бо для дробових не все порівнюване: `NaN != NaN`. Тому
`f64` має `PartialOrd`, але не `Ord`, і `vec_f64.sort()` не збереться (`sort_by` з
`total_cmp` — так).

**From і Into.** Реалізуєш `From` — і безкоштовно отримуєш `Into` в протилежний бік:

```rust
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self { Fahrenheit(c.0 * 9.0 / 5.0 + 32.0) }
}
let f = Fahrenheit::from(Celsius(100.0));
let f: Fahrenheit = Celsius(100.0).into();
```

**Оператори.** `a + b` — це виклик `Add::add(a, b)`:

```rust
use std::ops::Add;

impl Add for Vec2 {
    type Output = Vec2;                     // асоційований тип: що повертає +
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 { x: self.x + o.x, y: self.y + o.y }
    }
}
```

`type Output` — **асоційований тип**: тип, який реалізація обирає сама. `Iterator` має асоційований
тип `Item` — тип елементів, які він видає.

### Шаблон embedded-hal

Спрощено так виглядає трейт виводу з `embedded-hal`:

```rust
trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
}
```

Драйвер пишеться поверх трейту і нічого не знає про конкретне залізо:

```rust
struct Beeper<P: OutputPin> { pin: P }

impl<P: OutputPin> Beeper<P> {
    fn beep(&mut self, times: u32) {
        for _ in 0..times {
            self.pin.set_high();
            self.pin.set_low();
        }
    }
}
```

| Де працює | Що підставляємо як `P` |
|---|---|
| STM32 (тема 3) | `embassy_stm32::gpio::Output` — справжній вивід PA5 |
| Raspberry Pi | `rppal::gpio::OutputPin` |
| ПК, `cargo test` | `MockPin`, що рахує перемикання |

Той самий драйвер, нуль зайвих інструкцій (статична диспетчеризація), і тести без плати. У
справжньому `embedded-hal` методи повертають `Result`, а шини описані трейтами `I2c`, `SpiDevice`,
`DelayNs`; асинхронні версії — у `embedded-hal-async` (урок 18).

## Запусти приклад

```bash
cd tema-1-rust/code/lesson14
rustc --edition 2024 example.rs && ./example
```

**Що маєш побачити:**

```
=== Трейт і метод за замовчуванням ===
барометр: 1012.5
GPS: -1.0 (запасне значення)
=== Узагальнена функція ===
середнє барометра: Some(1011.25)
середнє GPS: None
=== dyn: різні типи в одному списку ===
барометр: 999.5
GPS: помилка NoResponse
=== Display і Add ===
(10.0, 5.0) + (0.5, -1.5) = (10.5, 3.5)
=== const generics: ковзне середнє на 3 ===
  додали 10 -> середнє 10.0
  додали 20 -> середнє 15.0
  додали 30 -> середнє 20.0
  додали 40 -> середнє 30.0
=== Драйвер поверх трейту ===
  PA5 = 1
  PA5 = 0
  PA5 = 1
  PA5 = 0
```

Зверни увагу на початок `main` у прикладі: спершу `let p = baro.read_or(0.0);`, і лише потім
`baro.name()`. Якщо записати обидва виклики в один `println!`, borrow checker скаже, що `baro`
позичено одночасно на читання (`name`) і на зміну (`read_or`). Спробуй — і прочитай помилку.

Спробуй ще: додай третій датчик (наприклад, `Thermometer`) з реалізацією `Sensor` і поклади в
список `sensors`. Прибери `impl fmt::Display for Vec2` і подивись, що скаже `println!("{pos}")`.

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Не всі методи трейту реалізовано | ``not all trait items implemented, missing: `read` `` | допиши метод або дай йому тіло в трейті |
| Операція з `T` без обмеження | ``binary operation `>` cannot be applied to type `T` `` | `T: PartialOrd` |
| `{}` для свого типу | ``doesn't implement `std::fmt::Display` `` | `impl fmt::Display` |
| Метод трейту "не знайдено" | ``cannot write into `String` `` (для `write!`) / ``no method named ... found`` | `use` трейту в області видимості |
| `Vec<dyn Sensor>` | ``the size for values of type `dyn Sensor` cannot be known`` | `Vec<Box<dyn Sensor>>` або `&dyn` |
| `dyn` з трейтом, що має `fn new() -> Self` | ``the trait is not dyn compatible`` | прибери такі методи з трейту або обмеж `where Self: Sized` |
| Чужий трейт для чужого типу (`Display for Vec<u8>`) | ``only traits defined in the current crate can be implemented for types defined outside`` | обгорни тип у newtype |
| `vec_f64.sort()` | ``the trait bound `{float}: Ord` is not satisfied`` | `v.sort_by(f64::total_cmp)` |

## Вправи

Файл: `code/lesson14/exercises.rs`.

```bash
rustc --edition 2024 exercises.rs && ./exercises
```

| № | Що зробити | Складність |
|---|---|---|
| 1 | `Display` для `GeoPoint` | ★ |
| 2 | `Add`, `Sub`, `Mul<f64>` для `Vec2` | ★★ |
| 3 | Трейт `Zone` для `Circle` і `Rect`, перевірка списку `&dyn Zone` | ★★ |
| 4 | `max_of<T: PartialOrd + Copy>` — узагальнений максимум | ★★ |
| 5 | `MovingAverage<const N: usize>` — ковзне середнє без купи | ★★★ |
| 6 | `OutputPin` для `MockPin` і драйвер `Blinker<P>` — шаблон `embedded-hal` | ★★★ |
| 7 | `From<Celsius> for Fahrenheit`, `FromStr for FlightMode` | ★★ |
| 8 | `read` для `FakeAltimeter` — метод трейту за замовчуванням працює сам | ★★ |

## Перевір себе

1. Що таке трейт і чим він відрізняється від структури?
   <details><summary>Відповідь</summary>Структура описує, які дані має тип. Трейт описує, що тип уміє робити (набір методів), і може бути реалізований для багатьох різних типів.</details>
2. Що означає `fn f<T: Sensor + Debug>(x: T)`?
   <details><summary>Відповідь</summary>Функція приймає значення будь-якого типу <code>T</code>, що реалізує і <code>Sensor</code>, і <code>Debug</code>; усередині можна викликати лише методи цих трейтів.</details>
3. Коли брати `dyn Trait`, а коли узагальнення `T: Trait`?
   <details><summary>Відповідь</summary><code>T: Trait</code> — за замовчуванням: швидше, без купи, тип відомий під час компіляції. <code>dyn Trait</code> — коли в одному списку чи змінній треба тримати значення різних типів, або щоб не роздувати код копіями.</details>
4. Навіщо трейт `OutputPin`, якщо можна викликати функції HAL напряму?
   <details><summary>Відповідь</summary>Драйвер, написаний поверх трейту, працює на будь-якому залізі, для якого трейт реалізовано (STM32, Raspberry Pi), і тестується на ПК з mock-виводом.</details>
5. Що дає `struct Buf<const N: usize> { data: [u8; N] }`?
   <details><summary>Відповідь</summary>Буфер, розмір якого задається під час компіляції: <code>Buf&lt;64&gt;</code>, <code>Buf&lt;256&gt;</code> — один код, різні розміри, без купи.</details>

## Коротко

- Трейт — набір методів, які тип зобов'язується мати; `impl Трейт for Тип`; методи за замовчуванням.
- Узагальнення: `fn f<T: Trait>(x: T)`, `impl Trait`, `where`; працюють зі швидкістю ручного коду (мономорфізація).
- `dyn Trait` за `&`/`Box` — різні типи разом, виклик через vtable.
- Стандартні трейти: `Debug`, `Display`, `Clone`, `Copy`, `PartialEq`, `PartialOrd`, `Default`, `From`, `FromStr`, `Add`.
- Const generics `<const N: usize>` — структури фіксованого розміру без купи.
- `embedded-hal`: драйвер поверх трейтів працює на будь-якому залізі і тестується з mock.
