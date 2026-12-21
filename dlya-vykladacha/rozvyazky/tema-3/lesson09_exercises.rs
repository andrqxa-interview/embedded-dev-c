// Тема 3, урок 9. Розв'язки вправ: байти протоколів I2C, SPI, UART і збирач рядків.
// Збірка: rustc --edition 2024 lesson09_exercises.rs && ./lesson09_exercises

// Вправа 1 (★): I2C-адреса 7-бітна (0x68), але на дроті перший байт = адреса << 1 | біт R/W
// (1 = читання). embassy робить це сам - ти передаєш 0x68, а HAL у C чекав (0x68 << 1).
fn i2c_address_byte(addr7: u8, read: bool) -> u8 {
    (addr7 << 1) | u8::from(read)
}

// Вправа 2 (★): у SPI-датчиків (BMP280, MPU-9250...) біт 7 адреси регістра означає "читання" (1)
// або "запис" (0). Сформуй перший байт команди.
fn spi_command(reg: u8, read: bool) -> u8 {
    if read { reg | 0x80 } else { reg & 0x7F }
}

// Вправа 3 (★★): MPU-6050 віддає 16-бітні значення двома байтами: спочатку старший (high),
// потім молодший (low) - "big-endian". Число знакове (i16). Підказка: i16::from_be_bytes.
fn from_big_endian(high: u8, low: u8) -> i16 {
    i16::from_be_bytes([high, low])
}

// Вправа 4 (★★): кадр UART 8N1: 1 стартовий біт (0), 8 бітів даних МОЛОДШИМ БІТОМ ВПЕРЕД,
// 1 стоповий (1). Поверни 10 рівнів лінії по черзі - так кадр виглядає в PulseView.
fn uart_frame(byte: u8) -> [u8; 10] {
    let mut bits = [0; 10];
    for (i, bit) in bits[1..9].iter_mut().enumerate() {
        *bit = (byte >> i) & 1;
    }
    bits[9] = 1;
    bits
}

// Вправа 5 (★★★): збирач рядків з UART. Байти приходять по одному.
// feed(c) додає символ у buf; '\r' ігнорує; на '\n' - рядок готовий: повернути його (без '\r' і '\n')
// і очистити buf (наступний feed почне новий рядок). Якщо в buf уже max_len символів, а '\n' ще
// немає - це сміття: очистити buf, overflow = true і skipping = true - пропускати всі символи до
// найближчого '\n' (хвіст зіпсованого рядка теж сміття). На '\n' в режимі skipping -
// skipping = false, рядок не повертати. Порожній рядок (одразу '\n') - не повертати.
// Буфер фіксований, як у прошивці без купи: max_len <= LINE_CAP.
const LINE_CAP: usize = 32;

struct LineAssembler {
    max_len: usize,
    buf: [u8; LINE_CAP],
    len: usize,
    overflow: bool,
    skipping: bool,
}

impl LineAssembler {
    fn new(max_len: usize) -> Self {
        Self {
            max_len,
            buf: [0; LINE_CAP],
            len: 0,
            overflow: false,
            skipping: false,
        }
    }

    fn feed(&mut self, c: u8) -> Option<&str> {
        match c {
            b'\r' => None,
            b'\n' => {
                let len = std::mem::take(&mut self.len);
                if std::mem::take(&mut self.skipping) || len == 0 {
                    return None;
                }
                std::str::from_utf8(&self.buf[..len]).ok()
            }
            _ if self.skipping => None,
            _ if self.len == self.max_len => {
                self.len = 0;
                self.overflow = true;
                self.skipping = true;
                None
            }
            _ => {
                self.buf[self.len] = c;
                self.len += 1;
                None
            }
        }
    }
}

// Вправа 6 (★★): подільник SPI - це 2, 4, 8, ... 256 від частоти шини (SPI1 сидить на APB2 = 84 МГц).
// Знайди НАЙМЕНШИЙ подільник, при якому f_шини / подільник <= max_hz
// (тобто найшвидший дозволений датчиком). Якщо навіть 256 замало - поверни 0.
fn spi_prescaler(pclk_hz: u32, max_hz: u32) -> u32 {
    (1..=8)
        .map(|k| 1 << k)
        .find(|&div| pclk_hz / div <= max_hz)
        .unwrap_or(0)
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    check(i2c_address_byte(0x68, false) == 0xD0, "1: MPU-6050 запис = 0xD0");
    check(i2c_address_byte(0x68, true) == 0xD1, "1: MPU-6050 читання = 0xD1");
    check(i2c_address_byte(0x76, false) == 0xEC, "1: BMP280 запис = 0xEC");

    check(spi_command(0xD0, true) == 0xD0, "2: 0xD0 вже має біт 7 - читання 0xD0");
    check(spi_command(0x75, true) == 0xF5, "2: WHO_AM_I 0x75, читання = 0xF5");
    check(spi_command(0xF4, false) == 0x74, "2: запис у 0xF4 = 0x74");

    check(from_big_endian(0x01, 0x00) == 256, "3: 0x0100 = 256");
    check(from_big_endian(0xFF, 0xFE) == -2, "3: 0xFFFE = -2");
    check(
        from_big_endian(0x40, 0x00) == 16384,
        "3: 16384 = 1 g при діапазоні ±2 g",
    );
    check(from_big_endian(0x80, 0x00) == -32768, "3: мінімальне значення");

    check(uart_frame(0x41) == [0, 1, 0, 0, 0, 0, 0, 1, 0, 1], "4: 'A' = 0x41");
    check(uart_frame(0x00) == [0, 0, 0, 0, 0, 0, 0, 0, 0, 1], "4: 0x00");
    let f = uart_frame(0xFF);
    check(f[0] == 0 && f[9] == 1 && f[5] == 1, "4: старт 0, стоп 1");

    let mut a = LineAssembler::new(16);
    let mut lines = Vec::new();
    for &c in b"$GNGGA,1\r\n\n$GNRMC,2\r\n" {
        if let Some(line) = a.feed(c) {
            lines.push(line.to_string());
        }
    }
    check(lines.len() == 2, "5: два рядки (порожній пропущено)");
    check(lines.last().map(String::as_str) == Some("$GNRMC,2"), "5: без \\r і \\n");
    check(!a.overflow, "5: переповнення не було");
    let mut b = LineAssembler::new(4);
    let mut got = Vec::new();
    for &c in b"123456\nok\n" {
        if let Some(line) = b.feed(c) {
            got.push(line.to_string());
        }
    }
    check(b.overflow, "5: довгий рядок -> overflow");
    check(got == ["ok"], "5: хвіст '56' викинуто, наступний рядок 'ok' прийнято");

    check(
        spi_prescaler(84_000_000, 10_000_000) == 16,
        "6: BMP280 до 10 МГц: 84/16 = 5.25 МГц",
    );
    check(
        spi_prescaler(84_000_000, 1_000_000) == 128,
        "6: до 1 МГц: 84/128 = 656 кГц",
    );
    check(
        spi_prescaler(84_000_000, 50_000_000) == 2,
        "6: швидкий датчик - мінімальний подільник 2",
    );
    check(
        spi_prescaler(84_000_000, 100_000) == 0,
        "6: 100 кГц недосяжно навіть з 256 -> 0",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
