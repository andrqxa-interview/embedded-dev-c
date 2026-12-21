// Тема 4, урок 8. Вправи: електроніка дрона і Raspberry Pi.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson08_exercises.rs && ./lesson08_exercises

// Вправа 1 (★): скільки банок (S) у LiPo за напругою повної батареї? Повна банка — 4.2 В.
// Правило: n = ceil((voltage - 0.2) / 4.2). Напруга <= 0 — 0.
// І напруга на одну банку (cells == 0 — 0). 4S LiPo X500: 16.8 В повна, 14.8 номінал.
fn cell_count(voltage: f64) -> u32 {
    if voltage <= 0.0 { 0 } else { ((voltage - 0.2) / 4.2).ceil() as u32 }
}

fn cell_voltage(voltage: f64, cells: u32) -> f64 {
    if cells == 0 { 0.0 } else { voltage / f64::from(cells) }
}

// Вправа 2 (★★): PWM для ESC: 1000 мкс = 0 % газу, 2000 мкс = 100 % (тема 3, урок 5).
// Поза межами — обмеж: менше 1000 -> 0 %, більше 2000 -> 100 %. Підказка: clamp.
fn pwm_to_throttle_percent(pulse_us: u16) -> f64 {
    (f64::from(pulse_us.clamp(1000, 2000)) - 1000.0) / 10.0
}

// Вправа 3 (★★★): кадр DShot — 16 бітів (тема 2, урок 10):
//   біти 15..5 — газ (11 бітів, 0..2047; більше — обмеж до 2047), біт 4 — запит телеметрії,
//   біти 3..0 — CRC = (value ^ (value >> 4) ^ (value >> 8)) & 0x0F, де value = (газ << 1) | T.
fn dshot_frame(throttle: u16, telemetry: bool) -> u16 {
    let value = (throttle.min(2047) << 1) | u16::from(telemetry);
    let crc = (value ^ (value >> 4) ^ (value >> 8)) & 0x0F;
    (value << 4) | crc
}

// Вправа 4 (★★): струм з аналогового датчика (як ArduPilot з BATT_AMP_PERVLT):
// напруга = adc * vref / (2^bits - 1); струм = напруга * amps_per_volt. bits == 0 — 0.
fn current_from_adc(adc: u16, vref: f64, bits: u32, amps_per_volt: f64) -> f64 {
    if bits == 0 {
        return 0.0;
    }
    let max_code = f64::from((1u32 << bits) - 1);
    f64::from(adc) * vref / max_code * amps_per_volt
}

// Вправа 5 (★★): параметр SERIALx_BAUD в ArduPilot — швидкість «у тисячах»:
// 57600 -> 57, 115200 -> 115, 921600 -> 921 (тобто baud / 1000 з відкиданням дробу).
// Підтримувані: 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600; інше — None.
fn serial_baud_param(baud: u32) -> Option<u32> {
    const SUPPORTED: [u32; 8] = [9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600];
    SUPPORTED.contains(&baud).then_some(baud / 1000)
}

// Вправа 6 (★★): чи вистачить BEC для Raspberry Pi 5? Потрібно: струм Pi (до 5 А під
// навантаженням з периферією) + 20 % запасу <= номінал BEC. Будь-що <= 0 — false.
// Саме тому Pi живимо від ОКРЕМОГО BEC 5 В 5 А, а не від 5 В польотного контролера.
fn bec_ok(load_a: f64, bec_rating_a: f64) -> bool {
    load_a > 0.0 && bec_rating_a > 0.0 && load_a * 1.2 <= bec_rating_a
}

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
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

    check(cell_count(16.8) == 4, "1: 16.8 В -> 4S (X500)");
    check(cell_count(12.6) == 3, "1: 12.6 В -> 3S");
    check(cell_count(0.0) == 0, "1: 0 В -> 0");
    check(near(cell_voltage(14.8, 4), 3.7, 1e-9), "1: 14.8 В / 4 банки = 3.7 В");
    check(near(cell_voltage(14.8, 0), 0.0, 1e-9), "1: 0 банок -> 0");

    check(near(pwm_to_throttle_percent(1500), 50.0, 1e-9), "2: 1500 мкс -> 50 %");
    check(near(pwm_to_throttle_percent(900), 0.0, 1e-9), "2: 900 мкс -> 0 % (обмеження)");
    check(near(pwm_to_throttle_percent(2100), 100.0, 1e-9), "2: 2100 мкс -> 100 %");

    check(dshot_frame(1046, false) == 0x82C6, "3: газ 1046 без телеметрії -> 0x82C6");
    check(dshot_frame(1046, true) == 0x82D7, "3: газ 1046 з телеметрією -> 0x82D7");
    check(dshot_frame(5000, false) == dshot_frame(2047, false), "3: газ 5000 обмежено до 2047");

    check(near(current_from_adc(2048, 3.3, 12, 17.0), 28.06, 0.01), "4: АЦП 2048/4095, 3.3 В, 17 А/В -> 28.06 А");
    check(near(current_from_adc(100, 3.3, 0, 17.0), 0.0, 1e-9), "4: bits 0 -> 0");

    check(serial_baud_param(921600) == Some(921), "5: 921600 -> SERIAL2_BAUD = 921");
    check(serial_baud_param(57600) == Some(57), "5: 57600 -> 57 (SiK-модем)");
    check(serial_baud_param(1000000).is_none(), "5: 1000000 — не з нашого списку");

    check(bec_ok(3.0, 5.0), "6: Pi 3 А від BEC 5 А — так");
    check(!bec_ok(4.5, 5.0), "6: 4.5 А + 20 % = 5.4 А > 5 А — ні");
    check(!bec_ok(3.0, 0.0), "6: BEC 0 А — ні");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
