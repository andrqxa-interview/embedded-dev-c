# Урок 9. Структури, методи, enum і модулі

> Тема 1 · аудиторія 5 год · самостійно 7 год

## Що вивчимо

- `struct` — як зібрати кілька значень в один тип (пакет телеметрії, точка маршруту);
- вкладені структури, масив структур, оновлення `..other`, кортежні структури і newtype;
- методи: блок `impl`, `&self`, `&mut self`, асоційовані функції на кшталт `new`;
- `#[derive(...)]`: `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`;
- `enum` з даними — "або те, або інше" з різним вмістом; розбір через `match`;
- байти числа замість `union`: `to_le_bytes`, `from_le_bytes`;
- модулі: `mod`, `pub`, файли модулів, `use`; приватність за замовчуванням.

## Навіщо це дрону / embedded-розробнику

Пакет телеметрії — це не одне число, а набір: час, координати, висота, заряд, режим. Передавати
їх у функції восьмома окремими параметрами незручно і небезпечно (легко переплутати порядок).
Структура збирає їх в одне ціле. Повідомлення MAVLink у крейті `mavlink` — це структури
(`HEARTBEAT_DATA`, `GPS_RAW_INT_DATA`), а все повідомлення — `enum` з варіантом на кожен тип.
Драйвери Rust embedded описують кожен пристрій структурою з методами: `uart.write(...)`,
`led.toggle()`. Модулі розкладають прошивку на частини: драйвер барометра, фільтр, протокол.

## Теорія

### struct

```rust
struct GeoPoint {
    lat: f64,   // широта, градуси
    lon: f64,   // довгота, градуси
}

let mut home = GeoPoint { lat: 50.4501, lon: 30.5234 };
println!("{:.4}", home.lat);   // доступ до поля - через крапку
home.lon = 30.5300;            // змінювати - лише якщо змінна mut
```

**Структура** — новий тип, що складається з **полів** різних типів. Аналогія: бланк польотного
журналу з графами "час", "координати", "висота" — кожен запис заповнює ті самі графи.

- Імена типів — `CamelCase` (`GeoPoint`, `Battery`), полів — `snake_case`.
- Створюючи значення, треба заповнити **всі** поля — "забутого" поля зі сміттям бути не може.
- Поля задаються іменами, порядок не важливий. Якщо змінна називається як поле — скорочення:
  `GeoPoint { lat, lon }` замість `GeoPoint { lat: lat, lon: lon }`.
- `mut` стосується всієї змінної: не можна зробити змінюваним лише одне поле.

**Оновлення з іншої структури** — взяти всі поля, крім перелічених:

```rust
let next = Telemetry { altitude: 42.0, ..t };   // решта полів - з t
```

### Вкладені структури і масив структур

```rust
struct Telemetry {
    time_ms: u32,
    position: GeoPoint,     // структура всередині структури
    altitude: f32,
    mode: FlightMode,
}

println!("{:.5}", t.position.lat);    // крапка за крапкою

let route = [
    GeoPoint { lat: 50.4501, lon: 30.5234 },
    GeoPoint { lat: 50.4520, lon: 30.5260 },
];
println!("{:.4}", route[1].lon);      // елемент масиву, потім поле
```

`size_of::<Telemetry>()` може бути більшим за суму полів: компілятор додає порожні байти
(**вирівнювання**), щоб процесору було зручно читати поля. На відміну від C, Rust ще й має право
**переставляти поля** для економії місця. Коли точний порядок у пам'яті важливий (обмін зі
структурою C, регістри), над структурою пишуть `#[repr(C)]` — урок 19.

### Кортежні структури і newtype

Структура може мати поля без імен — тоді вони нумеруються, як у кортежі:

```rust
struct Rgb(u8, u8, u8);
let red = Rgb(255, 0, 0);
println!("{}", red.0);
```

Особливо корисний випадок — структура з одним полем, **newtype** ("новий тип"):

```rust
struct Meters(f64);
struct Feet(f64);

fn set_altitude(alt: Meters) { /* ... */ }

set_altitude(Meters(120.0));   // OK
set_altitude(Feet(400.0));     // ПОМИЛКА: expected `Meters`, found `Feet`
```

Усередині — те саме `f64`, у пам'яті newtype не займає жодного зайвого байта. Але сплутати
одиниці тепер неможливо. Зонд NASA Mars Climate Orbiter у 1999 році розбився саме через плутанину
фунт-секунд і ньютон-секунд між двома командами.

### Методи: impl

Функції, що працюють з типом, записують у блок `impl` ("implementation"):

```rust
impl Battery {
    fn new(cells: u8, capacity_mah: u32) -> Self {   // асоційована функція: немає self
        Self { cells, capacity_mah, used_mah: 0 }
    }

    fn percent(&self) -> u32 {                       // метод: читає self
        (self.capacity_mah - self.used_mah) * 100 / self.capacity_mah
    }

    fn consume(&mut self, mah: u32) {                // метод: змінює self
        self.used_mah += mah;
    }
}

let mut pack = Battery::new(4, 5000);   // виклик асоційованої функції - через ::
pack.consume(1000);                     // виклик методу - через крапку
println!("{}%", pack.percent());
```

| Перший параметр | Означає | Аналог у C |
|---|---|---|
| немає `self` | асоційована функція, викликається `Type::f()` | `battery_init(...)` |
| `&self` | метод читає значення | `int battery_percent(const Battery *b)` |
| `&mut self` | метод змінює значення | `void battery_consume(Battery *b, ...)` |
| `self` | метод **забирає** значення собі (урок 10) | — |

- `Self` (з великої) — скорочення для імені типу всередині `impl`.
- `self.поле` — доступ до полів. Окремого `->`, як у C, немає: крапка працює і для значень, і для
  посилань — Rust сам "розіменовує".
- Конструкторів у мові немає; `new` — лише домовленість про ім'я звичайної функції.
- При виклику `pack.consume(1000)` Rust сам бере `&mut pack`. Тому змінна `pack` має бути `mut`.

| Ідея з ООП | Як у Rust |
|---|---|
| клас `Battery` | `struct Battery { ... }` + `impl Battery { ... }` |
| метод `pack.percent()` | `fn percent(&self)` — і викликається так само |
| конструктор | `fn new(...) -> Self` (домовленість) |
| приватні поля і методи | усе приватне за замовчуванням, публічне — `pub` |
| `this` | `self` |
| спадкування | **немає**; замість нього — трейти ([урок 14](14_treity_i_uzahalnennya.md)) і композиція |

### derive: готові можливості

Деякі можливості компілятор вміє дописати сам:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct GeoPoint {
    lat: f64,
    lon: f64,
}
```

| derive | Що дає |
|---|---|
| `Debug` | друк через `{:?}`: `GeoPoint { lat: 50.45, lon: 30.52 }`; `{:#?}` — гарно з відступами |
| `Clone` | метод `.clone()` — явна копія |
| `Copy` | значення копіюється автоматично при присвоєнні й передачі (як числа) |
| `PartialEq` | порівняння `==` і `!=` (у C структури порівнювали поле за полем) |
| `Default` | `GeoPoint::default()` — усі поля нульові / порожні |

`Copy` можна лише для типів, усі поля яких теж `Copy` (числа, `bool`, `char`, інші `Copy`-структури).
`String` чи `Vec` — не `Copy`. Чому — в уроці 10. Насправді `derive` — це **трейти** ("уміння" типу),
про них [урок 14](14_treity_i_uzahalnennya.md).

### enum з даними

В уроці 5 `enum` був простим переліком. Але варіанти можуть **нести дані** — і кожен свої:

```rust
enum Command {
    Takeoff { altitude: f32 },   // з іменованими полями
    Goto(GeoPoint),              // з одним значенням
    Loiter { seconds: u32 },
    Land,                        // без даних
}

let mission = [
    Command::Takeoff { altitude: 30.0 },
    Command::Goto(GeoPoint { lat: 50.452, lon: 30.526 }),
    Command::Land,
];

for cmd in &mission {
    match cmd {
        Command::Takeoff { altitude } => println!("зліт на {altitude} м"),
        Command::Goto(p) => println!("до {:.3}, {:.3}", p.lat, p.lon),
        Command::Loiter { seconds } => println!("висіти {seconds} с"),
        Command::Land => println!("посадка"),
    }
}
```

Такий тип називають **сумою типів** (sum type): значення — це **рівно один** з варіантів, і `match`
не дасть забути жоден. У C для цього пишуть `struct` з полем-міткою `type` і `union` з даними — і
сподіваються, що ніхто не прочитає поле не того варіанта. `Option<T>` з уроку 5 — саме такий
`enum`: `Some(T)` з даними і `None` без.

Перевірити варіант без розбору — макрос `matches!`: `matches!(cmd, Command::Goto(_) | Command::Rtl)`.

У `enum` теж можна писати `impl` з методами — як у структури.

### Байти числа замість union

У C, щоб подивитися на `float` як на 4 байти (для передачі по UART), використовують `union`. У
Rust `union` теж є, але читати його можна лише в `unsafe` — бо компілятор не знає, яке поле
"справжнє". Для перетворення числа в байти є безпечні методи:

```rust
let bytes = 15.4f32.to_le_bytes();         // [0x66, 0x66, 0x76, 0x41]
let back = f32::from_le_bytes(bytes);      // 15.4
let crc = u16::from_be_bytes([0x12, 0x34]); // 0x1234
```

`le` — little-endian (молодший байт першим, як у ПК і STM32), `be` — big-endian (як у мережевих
протоколах). Детально — тема 2.

### Модулі

Коли коду багато, його ділять на **модулі**. Модуль — простір імен з власною приватністю.
Можна оголосити його прямо у файлі:

```rust
mod geo {
    pub struct Point { pub x: f64, pub y: f64 }

    pub fn distance(a: &Point, b: &Point) -> f64 {
        square(a.x - b.x).sqrt()   // спрощено
    }

    fn square(v: f64) -> f64 { v * v }   // приватна: поза модулем не видно
}

let p = geo::Point { x: 1.0, y: 2.0 };   // шлях: модуль::ім'я
```

А частіше — в окремому файлі. Рядок `mod battery;` означає "модуль `battery` лежить у файлі
`battery.rs` поруч":

```
code/lesson09/
├── example.rs      mod battery;  use battery::Battery;
└── battery.rs      pub struct Battery { ... }  impl Battery { pub fn new ... }
```

```rust
// battery.rs
pub struct Battery {
    cells: u8,          // поле без pub - приватне
    capacity_mah: u32,
    used_mah: u32,
}

impl Battery {
    pub fn new(cells: u8, capacity_mah: u32) -> Self { ... }
    pub fn percent(&self) -> u32 { ... }
}

fn clamp(value: u32, low: u32, high: u32) -> u32 { ... }   // приватна функція модуля
```

```rust
// example.rs
mod battery;               // підключити файл battery.rs як модуль
use battery::Battery;      // скорочення: тепер можна писати просто Battery

let pack = Battery::new(4, 5000);
// pack.used_mah = 0;      // ПОМИЛКА: field `used_mah` of struct `Battery` is private
// battery::clamp(1, 0, 2); // ПОМИЛКА: function `clamp` is private
```

Головні правила:

- **Усе приватне за замовчуванням.** Відкрити назовні — `pub` перед `fn`, `struct`, полем, `mod`.
  Це протилежність C, де все видно, а приховують через `static`.
- Приватні поля змушують інші частини програми працювати через методи. Змінив устрій структури —
  змінюєш лише один модуль.
- `use шлях::Ім'я;` — скорочує шлях. `use` нічого не "включає", як `#include`, — лише дає коротке ім'я.
- Заголовкових файлів немає, include guards теж: компілятор сам бачить усі модулі, і подвійного
  визначення не буває.
- Збирати треба лише головний файл: `rustc example.rs` сам знайде `battery.rs` за рядком `mod`.

Модуль `battery` з підмодулями кладуть у папку: `battery/mod.rs` або `battery.rs` + папка `battery/`.
Як організувати великий проєкт з бібліотекою і тестами — [урок 13](13_cargo.md).

## Запусти приклад

```bash
cd tema-1-rust/code/lesson09
rustc --edition 2024 example.rs && ./example
```

**Що маєш побачити:**

```
=== struct ===
t=1000 мс  50.45010, 30.52340  alt=35.5 м  LOITER
t=1000 мс  50.45010, 30.52340  alt=42.0 м  RTL
size_of::<Telemetry>() = 32 байт
=== масив структур: маршрут ===
WP1: 50.4501, 30.5234
WP2: 50.4520, 30.5260
WP3: 50.4535, 30.5301
=== модуль battery ===
старт: 100% (4S)
хв 1: 80%
хв 2: 60%
хв 3: 40%
хв 4: 20% - LOW, повертаємося
=== enum з даними ===
зліт на 30 м
летимо до 50.4520, 30.5260
посадка
Takeoff { altitude: 30.0 }
=== newtype і байти ===
висота 35.5 м
15.4f32 у байтах (little-endian): [66, 66, 76, 41]
```

Останній рядок: `f32` 15.4 зберігається як 4 байти `0x41766666`; процесор ПК (і STM32) кладе
молодший байт першим, тому `to_le_bytes` дає їх у зворотному порядку.

Спробуй: в `example.rs` написати `pack.used_mah = 0;` або викликати `battery::clamp(5, 0, 3)` —
і прочитай, що компілятор каже про приватність. Прибери `Copy` з `derive` у `GeoPoint` і подивись,
де програма перестане збиратися (підказка до уроку 10).

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Не всі поля при створенні | ``missing field `altitude` in initializer`` | заповни всі або `..Default::default()` |
| Метод змінює поле, а параметр `&self` | ``cannot assign to `self.x`, which is behind a `&` reference`` | `&mut self` |
| Виклик методу з `&mut self` на незмінній змінній | ``cannot borrow `pack` as mutable`` | `let mut pack` |
| `Battery.new(...)` | помилка | асоційовані функції — через `::`: `Battery::new(...)` |
| `{:?}` для своєї структури | ``doesn't implement `Debug` `` | `#[derive(Debug)]` |
| `a == b` для структур | ``binary operation `==` cannot be applied`` | `#[derive(PartialEq)]` |
| Доступ до приватного поля з іншого модуля | ``field `x` of struct `T` is private`` | метод або `pub` на полі |
| `mod battery;` без файлу `battery.rs` | ``file not found for module `battery` `` | поклади файл поруч або виправ ім'я |
| Забутий варіант `enum` у `match` | ``non-exhaustive patterns`` | обробити або `_ =>` |

## Вправи

Файл: `code/lesson09/exercises.rs`.

```bash
rustc --edition 2024 exercises.rs && ./exercises
```

| № | Що зробити | Складність |
|---|---|---|
| 1 | `Point2D::distance` — відстань між двома точками | ★ |
| 2 | `TelemetryPacket::is_valid` — перевірка меж полів пакета | ★ |
| 3 | `FlightMode::from_mavlink` — режим за номером MAVLink або `None` | ★ |
| 4 | `FlightStats`: `new`, `add`, `average`, `max` (з `Option`) | ★★ |
| 5 | `Route` — масив точок фіксованого розміру: `add` з `Result`, `points`, `length` | ★★★ |
| 6 | `Command` — `enum` з даними: `needs_gps`, `fixed_duration_s` | ★★ |
| 7 | `Feet::to_meters` — newtype для одиниць | ★★ |

Додатково (без перевірки): винеси `Point2D` в модуль `geo.rs` поруч із `exercises.rs`, зроби потрібне
`pub` і підключи через `mod geo; use geo::Point2D;`.

## Перевір себе

1. Чим `&self` відрізняється від `&mut self` у методі?
   <details><summary>Відповідь</summary><code>&amp;self</code> — метод лише читає значення. <code>&amp;mut self</code> — може змінювати поля; викликати його можна тільки на <code>mut</code>-змінній.</details>
2. Як у Rust зробити "клас" `Motor` з "методами"?
   <details><summary>Відповідь</summary><code>struct Motor { ... }</code> і <code>impl Motor { fn new(...) -&gt; Self; fn set_throttle(&amp;mut self, t: f32); fn rpm(&amp;self) -&gt; u32; }</code>. Поля приватні, доступ — через методи.</details>
3. Чим `enum` з даними кращий за C-шну пару `type` + `union`?
   <details><summary>Відповідь</summary>Значення завжди рівно одного варіанта, і дані доступні лише через <code>match</code> на цей варіант. Прочитати "чужі" дані або забути варіант неможливо — компілятор перевіряє.</details>
4. Що означає відсутність `pub` у полі структури?
   <details><summary>Відповідь</summary>Поле приватне для модуля, де оголошено структуру: інші модулі не можуть ні читати, ні змінювати його напряму — лише через публічні методи.</details>
5. Навіщо newtype `struct Meters(f64)`, якщо можна просто `f64`?
   <details><summary>Відповідь</summary>Щоб компілятор не дав сплутати одиниці: функція, що чекає <code>Meters</code>, не прийме <code>Feet</code> чи напругу. У пам'яті це те саме <code>f64</code>, тож ціни немає.</details>

## Коротко

- `struct Name { поле: тип }` — свій тип; усі поля заповнюються при створенні; `..other` — решта з іншого значення.
- Методи — у `impl`: `&self` читає, `&mut self` змінює, без `self` — асоційована функція (`Type::new`).
- `#[derive(Debug, Clone, Copy, PartialEq, Default)]` — готові можливості від компілятора.
- `enum` з даними — "рівно один варіант зі своїм вмістом"; розбір через `match`.
- Newtype `struct Meters(f64)` — безпека одиниць без витрат; байти числа — `to_le_bytes`.
- Модулі: `mod name;` (файл `name.rs`), усе приватне за замовчуванням, відкривається `pub`, `use` — коротке ім'я.
