// Тема 3, урок 10. Розв'язки вправ: NMEA (сума, координати, RMC), кути з акселерометра, висота,
// курс, компенсація BMP280.
// Збірка: rustc --edition 2024 lesson10_exercises.rs && ./lesson10_exercises

use std::f64::consts::PI;

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

// Вправа 1 (★★): перевірити контрольну суму NMEA-рядка "$....*HH":
// XOR усіх символів МІЖ '$' і '*' має дорівнювати числу HH (дві hex-цифри, великі або малі).
// Немає '$' на початку, немає '*' або цифр після нього - false.
// Підказки: strip_prefix, split_once, u8::from_str_radix(.., 16), bytes().fold(..).
fn nmea_checksum_ok(line: &str) -> bool {
    let Some((body, sum)) = line.strip_prefix('$').and_then(|l| l.split_once('*')) else {
        return false;
    };
    let Some(hex) = sum.get(..2) else {
        return false;
    };
    u8::from_str_radix(hex, 16) == Ok(body.bytes().fold(0, |acc, b| acc ^ b))
}

// Вправа 2 (★★): NMEA пише координати як ГГММ.ммммм (градуси і мінути): "5027.00600" = 50° 27.006'.
// Переведи в градуси * 10^7 (ціле, як у прошивці і MAVLink): 50 + 27.006 / 60 = 50.4501 -> 504501000.
// Півкуля "S" або "W" - від'ємне. Порожнє або зіпсоване поле -> 0. Можна через f64: parse + round.
fn nmea_to_e7(value: &str, hemisphere: &str) -> i32 {
    let Ok(v) = value.parse::<f64>() else {
        return 0;
    };
    let deg = (v / 100.0).trunc();
    let e7 = ((deg + (v - deg * 100.0) / 60.0) * 1e7).round() as i32;
    if hemisphere == "S" || hemisphere == "W" {
        -e7
    } else {
        e7
    }
}

// Вправа 3 (★★★): розібрати $GNRMC (або $GPRMC). Поля після розрізання за комами:
// 0 "GNRMC", 1 час, 2 статус (A = дійсні, V = немає фіксу), 3 широта, 4 N/S, 5 довгота, 6 E/W,
// 7 швидкість у вузлах, ... Повертай Some лише якщо: сума правильна, тип закінчується на "RMC",
// статус "A". Тоді (широта_e7, довгота_e7, швидкість у км/год; 1 вузол = 1.852 км/год).
// Порожні поля (",,") теж поля: line.split(',') їх не пропускає - зручно. Не забудь відрізати "*HH".
fn parse_rmc(line: &str) -> Option<(i32, i32, f64)> {
    if !nmea_checksum_ok(line) {
        return None;
    }
    let (body, _) = line[1..].split_once('*')?;
    let f: Vec<&str> = body.split(',').collect();
    if f.len() < 8 || !f[0].ends_with("RMC") || f[2] != "A" {
        return None;
    }
    let knots: f64 = f[7].parse().ok()?;
    Some((nmea_to_e7(f[3], f[4]), nmea_to_e7(f[5], f[6]), knots * 1.852))
}

// Вправа 4 (★★): кути нахилу з акселерометра (в градусах), коли дрон не прискорюється:
// roll = atan2(ay, az),  pitch = atan2(-ax, sqrt(ay*ay + az*az)). Радіани -> градуси: .to_degrees().
// У прошивці (no_std) f32::atan2 немає - там ті самі формули з крейта libm (див. урок).
fn accel_angles(ax: f64, ay: f64, az: f64) -> (f64, f64) {
    (
        ay.atan2(az).to_degrees(),
        (-ax).atan2((ay * ay + az * az).sqrt()).to_degrees(),
    )
}

// Вправа 5 (★★): висота з тиску (барометрична формула), метри:
// h = 44330 * (1 - (p / p0)^(1 / 5.255)). Одиниці p і p0 однакові (гПа або Па). p0 <= 0 -> 0.
fn altitude_from_pressure(p: f64, p0: f64) -> f64 {
    if p0 <= 0.0 {
        return 0.0;
    }
    44330.0 * (1.0 - (p / p0).powf(1.0 / 5.255))
}

// Вправа 6 (★★): курс з магнітометра (модуль лежить горизонтально), градуси 0..360 (360 -> 0):
// heading = atan2(y, x) у градусах + схилення declination; загорни в [0, 360) (rem_euclid).
fn heading_deg(x: f64, y: f64, declination: f64) -> f64 {
    (y.atan2(x) * 180.0 / PI + declination).rem_euclid(360.0)
}

// Вправа 7 (★★★): компенсація BMP280 - цілочисельні формули з даташиту Bosch (розд. 8.2).
// Датчик віддає "сирі" adc_t і adc_p; без калібрувальних коефіцієнтів (регістри 0x88..0x9F) вони
// нічого не означають. Температура (соті °C) і t_fine:
//   var1 = (((adc_t >> 3) - (T1 << 1)) * T2) >> 11;
//   var2 = (((((adc_t >> 4) - T1) * ((adc_t >> 4) - T1)) >> 12) * T3) >> 14;
//   t_fine = var1 + var2;   T = (t_fine * 5 + 128) >> 8;
// Тиск (Па * 256, 64-бітна версія):
//   var1 = t_fine - 128000;  var2 = var1 * var1 * P6;  var2 += (var1 * P5) << 17;  var2 += P4 << 35;
//   var1 = ((var1 * var1 * P3) >> 8) + ((var1 * P2) << 12);  var1 = ((1 << 47) + var1) * P1 >> 33;
//   якщо var1 == 0 -> 0;  p = 1048576 - adc_p;  p = ((p << 31) - var2) * 3125 / var1;
//   var1 = (P9 * (p >> 13) * (p >> 13)) >> 25;  var2 = (P8 * p) >> 19;  p = ((p + var1 + var2) >> 8) + (P7 << 4);
// Усе для тиску - в i64 (i64::from(c.p6) і т. д.). На відміну від C, зсув вліво від'ємного числа в Rust
// визначений (це просто множення на 2^n), тож формули можна переписати як є.
#[derive(Clone, Copy)]
struct Bmp280Calib {
    t1: u16,
    t2: i16,
    t3: i16,
    p1: u16,
    p2: i16,
    p3: i16,
    p4: i16,
    p5: i16,
    p6: i16,
    p7: i16,
    p8: i16,
    p9: i16,
}

// Повертає (температура в сотих °C, t_fine).
fn bmp280_temp(c: &Bmp280Calib, adc_t: i32) -> (i32, i32) {
    let t1 = i32::from(c.t1);
    let var1 = (((adc_t >> 3) - (t1 << 1)) * i32::from(c.t2)) >> 11;
    let d = (adc_t >> 4) - t1;
    let var2 = (((d * d) >> 12) * i32::from(c.t3)) >> 14;
    let t_fine = var1 + var2;
    ((t_fine * 5 + 128) >> 8, t_fine)
}

fn bmp280_pressure(c: &Bmp280Calib, adc_p: i32, t_fine: i32) -> u32 {
    let mut var1 = i64::from(t_fine) - 128_000;
    let mut var2 = var1 * var1 * i64::from(c.p6);
    var2 += (var1 * i64::from(c.p5)) << 17;
    var2 += i64::from(c.p4) << 35;
    var1 = ((var1 * var1 * i64::from(c.p3)) >> 8) + ((var1 * i64::from(c.p2)) << 12);
    var1 = (((1i64 << 47) + var1) * i64::from(c.p1)) >> 33;
    if var1 == 0 {
        return 0;
    }
    let mut p = 1_048_576 - i64::from(adc_p);
    p = (((p << 31) - var2) * 3125) / var1;
    let var1 = (i64::from(c.p9) * (p >> 13) * (p >> 13)) >> 25;
    let var2 = (i64::from(c.p8) * p) >> 19;
    (((p + var1 + var2) >> 8) + (i64::from(c.p7) << 4)) as u32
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

    const RMC: &str = "$GNRMC,083559.00,A,5027.00600,N,03031.40400,E,0.052,,291126,,,A*63";
    check(
        nmea_checksum_ok("$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47"),
        "1: класичний GGA *47",
    );
    check(nmea_checksum_ok(RMC), "1: GNRMC *63");
    check(!nmea_checksum_ok(&RMC.replace("*63", "*64")), "1: зіпсована сума");
    check(
        !nmea_checksum_ok(&RMC.replace("5027.006", "5027.007")),
        "1: зіпсований символ даних",
    );
    check(!nmea_checksum_ok("GNRMC,083559.00*63"), "1: немає '$'");
    check(!nmea_checksum_ok("$GNRMC,083559.00"), "1: немає '*'");
    check(!nmea_checksum_ok(""), "1: порожній рядок");

    check(nmea_to_e7("5027.00600", "N") == 504_501_000, "2: широта Києва");
    check(nmea_to_e7("03031.40400", "E") == 305_234_000, "2: довгота Києва");
    check(
        nmea_to_e7("3352.12800", "S") == -338_688_000,
        "2: південна півкуля - мінус",
    );
    check(nmea_to_e7("", "N") == 0, "2: порожньо -> 0");

    let r = parse_rmc(RMC);
    check(matches!(r, Some((504_501_000, 305_234_000, _))), "3: координати з RMC");
    check(
        r.is_some_and(|(_, _, kmh)| near(kmh, 0.0963, 1e-3)),
        "3: 0.052 вузла = 0.096 км/год",
    );
    check(
        parse_rmc("$GNRMC,083600.00,V,,,,,,,291126,,,N*61").is_none(),
        "3: статус V (немає фіксу) -> None",
    );
    check(
        parse_rmc(&RMC.replace("*63", "*00")).is_none(),
        "3: погана сума -> None",
    );
    check(
        parse_rmc("$GNGGA,083559.00,5027.00600,N,03031.40400,E,1,09,0.95,179.3,M,27.1,M,,*4A").is_none(),
        "3: це GGA, а не RMC -> None",
    );

    let (roll, pitch) = accel_angles(0.0, 0.0, 1.0);
    check(
        near(roll, 0.0, 1e-6) && near(pitch, 0.0, 1e-6),
        "4: лежить рівно -> 0, 0",
    );
    check(near(accel_angles(0.0, 1.0, 0.0).0, 90.0, 1e-6), "4: на боці -> крен 90");
    let (roll, pitch) = accel_angles(-0.5, 0.0, 0.866_025_4);
    check(
        near(pitch, 30.0, 0.01) && near(roll, 0.0, 1e-6),
        "4: ніс угору на 30 градусів",
    );

    check(
        near(altitude_from_pressure(1013.25, 1013.25), 0.0, 1e-9),
        "5: той самий тиск -> 0 м",
    );
    check(
        near(altitude_from_pressure(1001.0, 1013.25), 102.49, 0.05),
        "5: мінус 12.25 гПа ~ +102 м",
    );
    check(
        near(altitude_from_pressure(89900.0, 101_325.0), 997.8, 0.5),
        "5: у Па: ~1 км",
    );
    check(altitude_from_pressure(1000.0, 0.0) == 0.0, "5: p0 = 0 -> 0");

    check(near(heading_deg(1.0, 0.0, 0.0), 0.0, 1e-9), "6: x вперед -> 0");
    check(near(heading_deg(0.0, 1.0, 0.0), 90.0, 1e-9), "6: 90");
    check(near(heading_deg(0.0, -1.0, 0.0), 270.0, 1e-9), "6: -90 -> 270");
    check(near(heading_deg(1.0, -0.01, 8.0), 7.427, 0.01), "6: схилення +8");
    check(
        near(heading_deg(1.0, 0.0, -8.0), 352.0, 1e-9),
        "6: від'ємний результат загортається",
    );

    // Приклад з даташиту Bosch BMP280: коефіцієнти і сирі значення -> 25.08 °C, ~100653 Па
    let cal = Bmp280Calib {
        t1: 27504,
        t2: 26435,
        t3: -1000,
        p1: 36477,
        p2: -10685,
        p3: 3024,
        p4: 2855,
        p5: 140,
        p6: -7,
        p7: 15500,
        p8: -14600,
        p9: 6000,
    };
    let (t, t_fine) = bmp280_temp(&cal, 519_888);
    check(
        t == 2508 && t_fine == 128_422,
        "7: температура 25.08 °C, t_fine = 128422",
    );
    check(
        bmp280_pressure(&cal, 415_148, t_fine) == 25_767_233,
        "7: тиск 25767233 / 256 = 100653.25 Па (Q24.8)",
    );
    let zero = Bmp280Calib { p1: 0, ..cal };
    check(
        bmp280_pressure(&zero, 415_148, t_fine) == 0,
        "7: P1 = 0 -> захист від ділення на нуль",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
