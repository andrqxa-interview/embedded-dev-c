//! Маленький парсер NMEA 0183 для GPS: RMC (час, статус, координати, швидкість) і GGA (фікс, супутники,
//! висота) від будь-якого "talker": $GP (GPS), $GN (кілька систем), $GL (ГЛОНАСС)...
//! Без купи і без `f32`: усе в цілих, як у польотних контролерах.

pub const MAX_LINE: usize = 96; // стандарт: до 82 символів + запас

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpsFix {
    pub rmc_valid: bool, // RMC: статус 'A' (дані дійсні)
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub lat_e7: i32,           // широта * 10^7, північ "+" (50.4501° = 504501000)
    pub lon_e7: i32,           // довгота * 10^7, схід "+"
    pub speed_knots_x100: u32, // швидкість у сотих вузла (1 вузол = 0.514 м/с)
    pub fix_quality: u8,       // GGA: 0 = немає фіксу, 1 = GPS, 2 = DGPS ...
    pub sats: u8,              // GGA: супутників у розв'язку
    pub alt_cm: i32,           // GGA: висота над рівнем моря, см
}

/// Збирач рядка з окремих байтів (байти приходять з UART по одному).
pub struct LineAssembler {
    buf: [u8; MAX_LINE],
    len: usize,
    overflow: bool,
}

impl Default for LineAssembler {
    fn default() -> Self {
        Self {
            buf: [0; MAX_LINE],
            len: 0,
            overflow: false,
        }
    }
}

impl LineAssembler {
    /// Додати байт. `Some` - готовий повний рядок "$....*HH" (без \r\n).
    pub fn feed(&mut self, c: u8) -> Option<&str> {
        match c {
            b'$' => {
                // початок нового речення - усе попереднє відкидаємо
                self.buf[0] = c;
                self.len = 1;
                self.overflow = false;
                None
            }
            b'\r' => None,
            b'\n' => {
                let len = core::mem::take(&mut self.len);
                let ok = len > 0 && !core::mem::take(&mut self.overflow) && self.buf[0] == b'$';
                if ok {
                    core::str::from_utf8(&self.buf[..len]).ok()
                } else {
                    None
                }
            }
            _ if self.len == MAX_LINE => {
                self.overflow = true;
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

/// Контрольна сума: XOR усіх символів між '$' і '*' дорівнює HH після '*'.
pub fn checksum_ok(line: &str) -> bool {
    let Some((body, sum)) = line.strip_prefix('$').and_then(|l| l.split_once('*')) else {
        return false;
    };
    let Some(hex) = sum.get(..2) else {
        return false;
    };
    u8::from_str_radix(hex, 16) == Ok(body.bytes().fold(0, |acc, b| acc ^ b))
}

/// Поле номер index (0 = "GNRMC") без '$' і без "*HH".
pub fn field(line: &str, index: usize) -> Option<&str> {
    let body = line.strip_prefix('$').unwrap_or(line);
    let body = body.split_once('*').map_or(body, |(b, _)| b);
    body.split(',').nth(index)
}

/// "123.45" -> 12345 при decimals = 2: ціла частина і до decimals знаків дробу.
fn parse_fixed(s: &str, decimals: u32) -> Option<i32> {
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |rest| (true, rest));
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if int.is_empty() || !digits(int) || !digits(frac) {
        return None;
    }
    let mut v: i32 = int.parse().ok()?;
    for i in 0..decimals as usize {
        let d = frac.as_bytes().get(i).map_or(0, |b| b - b'0');
        v = v.checked_mul(10)?.checked_add(i32::from(d))?;
    }
    Some(if neg { -v } else { v })
}

/// "4807.038" + "N" -> 481173000 (градуси * 10^7). `None` для порожнього або зіпсованого поля.
pub fn parse_coord(value: &str, hemisphere: &str) -> Option<i32> {
    let v = parse_fixed(value, 5).filter(|&v| v >= 0)?; // ddmm.mmmmm * 10^5
    let deg = v / 10_000_000; // 10^5 (дріб) * 100 (хвилини)
    let minutes_e5 = v % 10_000_000;
    let e7 = deg * 10_000_000 + (i64::from(minutes_e5) * 5 / 3) as i32; // хвилини * 10^5 * 100 / 60
    match hemisphere {
        "N" | "E" => Some(e7),
        "S" | "W" => Some(-e7),
        _ => None,
    }
}

fn two_digits(s: &str, at: usize) -> Option<u8> {
    s.get(at..at + 2)?.parse().ok()
}

fn parse_rmc(line: &str, fix: &mut GpsFix) -> bool {
    // 1 час hhmmss.ss, 2 статус A/V, 3-4 широта, 5-6 довгота, 7 швидкість (вузли)
    if let Some(t) = field(line, 1).filter(|t| t.len() >= 6) {
        fix.hour = two_digits(t, 0).unwrap_or(fix.hour);
        fix.minute = two_digits(t, 2).unwrap_or(fix.minute);
        fix.second = two_digits(t, 4).unwrap_or(fix.second);
    }
    let Some(status) = field(line, 2) else {
        return false;
    };
    fix.rmc_valid = status == "A";
    if !fix.rmc_valid {
        return true; // рядок коректний, просто фіксу ще немає
    }
    let f = |i| field(line, i).unwrap_or("");
    if let Some(lat) = parse_coord(f(3), f(4)) {
        fix.lat_e7 = lat;
    }
    if let Some(lon) = parse_coord(f(5), f(6)) {
        fix.lon_e7 = lon;
    }
    if let Some(v) = parse_fixed(f(7), 2).filter(|&v| v >= 0) {
        fix.speed_knots_x100 = v as u32;
    }
    true
}

fn parse_gga(line: &str, fix: &mut GpsFix) -> bool {
    // 6 якість фіксу, 7 кількість супутників, 9 висота (м)
    let f = |i| field(line, i).unwrap_or("");
    if let Some(q) = parse_fixed(f(6), 0) {
        fix.fix_quality = q as u8;
    }
    if let Some(n) = parse_fixed(f(7), 0) {
        fix.sats = n as u8;
    }
    if let Some(alt) = parse_fixed(f(9), 2) {
        fix.alt_cm = alt;
    }
    true
}

/// Розібрати рядок RMC або GGA і оновити fix. false - не той тип, погана сума або формат.
pub fn parse(line: &str, fix: &mut GpsFix) -> bool {
    if !checksum_ok(line) {
        return false;
    }
    match field(line, 0) {
        Some(t) if t.len() == 5 && t.ends_with("RMC") => parse_rmc(line, fix), // 2 букви talker + 3 тип
        Some(t) if t.len() == 5 && t.ends_with("GGA") => parse_gga(line, fix),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RMC: &str = "$GNRMC,083559.00,A,5027.00600,N,03031.40400,E,0.052,,291126,,,A*63";
    const GGA: &str = "$GNGGA,083559.00,5027.00600,N,03031.40400,E,1,09,0.95,179.3,M,27.1,M,,*4A";

    #[test]
    fn checksum() {
        assert!(checksum_ok(
            "$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47"
        ));
        assert!(checksum_ok(RMC));
        assert!(!checksum_ok(&RMC.replace("*63", "*64")));
        assert!(!checksum_ok("GNRMC,083559.00*63"));
        assert!(!checksum_ok("$GNRMC,083559.00"));
        assert!(!checksum_ok(""));
    }

    #[test]
    fn coordinates() {
        assert_eq!(parse_coord("5027.00600", "N"), Some(504_501_000));
        assert_eq!(parse_coord("03031.40400", "E"), Some(305_234_000));
        assert_eq!(parse_coord("4807.038", "N"), Some(481_173_000));
        assert_eq!(parse_coord("3352.12800", "S"), Some(-338_688_000));
        assert_eq!(parse_coord("", "N"), None);
    }

    #[test]
    fn rmc_and_gga() {
        let mut fix = GpsFix::default();
        assert!(parse(RMC, &mut fix));
        assert!(parse(GGA, &mut fix));
        let want = GpsFix {
            rmc_valid: true,
            hour: 8,
            minute: 35,
            second: 59,
            lat_e7: 504_501_000,
            lon_e7: 305_234_000,
            speed_knots_x100: 5,
            fix_quality: 1,
            sats: 9,
            alt_cm: 17_930,
        };
        assert_eq!(fix, want);
        assert!(parse("$GNRMC,083600.00,V,,,,,,,291126,,,N*61", &mut fix));
        assert!(!fix.rmc_valid, "статус V - фіксу немає");
        assert!(!parse(&RMC.replace("*63", "*00"), &mut fix));
    }

    #[test]
    fn assembler() {
        let mut a = LineAssembler::default();
        let mut got = Vec::new();
        for b in format!("garbage{RMC}\r\n$GN,toolong{}\r\n", "x".repeat(MAX_LINE)).bytes() {
            if let Some(line) = a.feed(b) {
                got.push(line.to_string());
            }
        }
        assert_eq!(got, [RMC], "сміття до '$' і задовгий рядок відкинуто");
    }
}
