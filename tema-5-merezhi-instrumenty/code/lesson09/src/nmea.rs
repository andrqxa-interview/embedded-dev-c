//! Розбір NMEA-речення GGA від GPS-модуля (тема 3, урок 10):
//!   $GPGGA,час,широта,N/S,довгота,E/W,якість фіксації,супутники,HDOP,висота,M,...*CS
//! CS - XOR усіх символів між '$' і '*', двома шістнадцятковими цифрами.

pub const MAX_LEN: usize = 82; // найдовше речення за стандартом NMEA 0183, разом з $ і *CS

#[derive(Debug, Clone, PartialEq)]
pub struct GgaFix {
    pub lat_deg: f64,     // градуси, південь - від'ємні
    pub lon_deg: f64,     // градуси, захід - від'ємні
    pub fix_quality: u32, // 0 - немає фіксації, 1 - GPS, 2 - DGPS ...
    pub satellites: u32,
    pub altitude_m: f64, // над рівнем моря
}

/// Контрольна сума між '$' і '*'. Немає '$' на початку або немає '*' - None.
pub fn checksum(sentence: &str) -> Option<u8> {
    let body = sentence.strip_prefix('$')?;
    let (fields, _) = body.split_once('*')?;
    Some(fields.bytes().fold(0, |sum, b| sum ^ b))
}

/// Чи збігається сума після '*' з порахованою. Після двох цифр - лише кінець рядка або "\r\n".
pub fn checksum_ok(sentence: &str) -> bool {
    let Some(sum) = checksum(sentence) else {
        return false;
    };
    let (_, tail) = sentence.split_once('*').unwrap_or_default();
    let digits = tail.strip_suffix("\r\n").unwrap_or(tail);
    digits.len() == 2
        && digits.bytes().all(|c| c.is_ascii_hexdigit())
        && u8::from_str_radix(digits, 16) == Ok(sum)
}

/// Розібрати GGA. None - не GGA, погана сума, задовге речення або зіпсовані поля.
/// Без фіксації (якість 0, порожні координати) - Some, fix_quality = 0, координати 0.
pub fn parse_gga(sentence: &str) -> Option<GgaFix> {
    if sentence.len() > MAX_LEN + 2 || !checksum_ok(sentence) {
        return None; // +2 - можливі \r\n
    }
    let (body, _) = sentence.split_once('*')?;
    // split(',') зберігає порожні поля - а в NMEA вони значущі (у C strtok їх пропускав би).
    let f: Vec<&str> = body.split(',').collect();
    if f.len() < 10 || f[0].len() != 6 || !f[0].ends_with("GGA") {
        return None;
    }
    let fix = GgaFix {
        lat_deg: parse_coordinate(f[2], f[3], 'N', 'S')?,
        lon_deg: parse_coordinate(f[4], f[5], 'E', 'W')?,
        fix_quality: parse_int(f[6])?,
        satellites: parse_int(f[7])?,
        altitude_m: parse_float(f[9])?,
    };
    if fix.fix_quality > 0 && (f[2].is_empty() || f[4].is_empty()) {
        return None; // кажуть "є фіксація", а координат немає
    }
    Some(fix)
}

// Число з поля цілком (порожнє поле - 0). Сміття в полі - None.
fn parse_float(field: &str) -> Option<f64> {
    if field.is_empty() {
        Some(0.0)
    } else {
        field.parse().ok()
    }
}

fn parse_int(field: &str) -> Option<u32> {
    if field.is_empty() {
        return Some(0);
    }
    field.parse().ok().filter(|&v| v <= 1000)
}

// "ddmm.mmmm" (або "dddmm.mmmm") + півкуля -> градуси. Обидва поля порожні - 0.
fn parse_coordinate(value: &str, hemisphere: &str, positive: char, negative: char) -> Option<f64> {
    if value.is_empty() && hemisphere.is_empty() {
        return Some(0.0);
    }
    let raw = parse_float(value)?;
    if raw < 0.0 || hemisphere.len() != 1 {
        return None;
    }
    let degrees = (raw / 100.0).trunc();
    let minutes = raw - degrees * 100.0;
    if minutes >= 60.0 {
        return None;
    }
    let result = degrees + minutes / 60.0;
    match hemisphere.chars().next() {
        Some(c) if c == positive => Some(result),
        Some(c) if c == negative => Some(-result),
        _ => None,
    }
}
