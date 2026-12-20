// Тема 4, урок 3. Вправи: пакет MAVLink 2 своїми руками — без бібліотеки.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson03_exercises.rs && ./lesson03_exercises
// Еталонні байти в main() — справжні пакети: наш HEARTBEAT з lesson03_connect --hex
// і пакети, зібрані бібліотекою MAVLink. Якщо твій код дає ті самі байти — ти розумієш
// протокол на рівні бібліотеки.

// Вправа 1 (★): CRC-16/MCRF4XX (у MAVLink її називають X.25). Початкове значення 0xFFFF.
// Для кожного байта b:
//     tmp = b ^ (молодший байт crc)          (u8)
//     tmp = tmp ^ (tmp << 4)                 (знову u8 — старші біти відкидаємо!)
//     crc = (crc >> 8) ^ (tmp << 8) ^ (tmp << 3) ^ (tmp >> 4)    (уже як u16)
// Перевірка: CRC рядка "123456789" = 0x6F91.
fn crc_accumulate(b: u8, crc: u16) -> u16 {
    let mut tmp = b ^ (crc as u8);
    tmp ^= tmp << 4;
    let tmp = u16::from(tmp);
    (crc >> 8) ^ (tmp << 8) ^ (tmp << 3) ^ (tmp >> 4)
}

fn crc_x25(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |crc, &b| crc_accumulate(b, crc))
}

/// CRC_EXTRA — «відбиток» опису повідомлення; його немає в пакеті, але він входить у CRC.
/// Якщо в GCS і автопілота різні версії опису — CRC не зійдеться, і пакет відкинуть.
/// (Готова функція, змінювати не треба.)
fn crc_extra_for(msgid: u32) -> Option<u8> {
    match msgid {
        0 => Some(50),   // HEARTBEAT
        1 => Some(124),  // SYS_STATUS
        33 => Some(104), // GLOBAL_POSITION_INT
        76 => Some(152), // COMMAND_LONG
        77 => Some(143), // COMMAND_ACK
        _ => None,       // невідоме нам повідомлення
    }
}

// Вправа 2 (★): числа в MAVLink — little-endian (молодший байт перший).
// Зібрати u32 з 4 байтів p[0..4]. Напиши зсувами (<<), потім порівняй з u32::from_le_bytes.
fn read_u32_le(p: &[u8]) -> u32 {
    u32::from(p[0]) | (u32::from(p[1]) << 8) | (u32::from(p[2]) << 16) | (u32::from(p[3]) << 24)
}

/// Корисне навантаження HEARTBEAT (9 байтів):
///   [0..4] custom_mode (u32), [4] type, [5] autopilot, [6] base_mode,
///   [7] system_status, [8] mavlink_version
/// (поля впорядковано за розміром: спершу 4-байтові, потім 1-байтові)
#[derive(Debug, PartialEq)]
struct HeartbeatInfo {
    custom_mode: u32,
    mav_type: u8,
    autopilot: u8,
    base_mode: u8,
}

// Вправа 2 (продовження): розібрати payload HEARTBEAT у структуру.
fn decode_heartbeat(payload: &[u8]) -> HeartbeatInfo {
    HeartbeatInfo { custom_mode: read_u32_le(payload), mav_type: payload[4], autopilot: payload[5], base_mode: payload[6] }
}

// Вправа 3 (★): біт 7 (значення 128, MAV_MODE_FLAG_SAFETY_ARMED) у base_mode = мотори увімкнено.
fn is_armed(base_mode: u8) -> bool {
    base_mode & 0x80 != 0
}

// І назва режиму ArduCopter за custom_mode:
// 0 STABILIZE, 2 ALT_HOLD, 3 AUTO, 4 GUIDED, 5 LOITER, 6 RTL, 9 LAND, інше — "UNKNOWN".
fn copter_mode_name(custom_mode: u32) -> &'static str {
    match custom_mode {
        0 => "STABILIZE",
        2 => "ALT_HOLD",
        3 => "AUTO",
        4 => "GUIDED",
        5 => "LOITER",
        6 => "RTL",
        9 => "LAND",
        _ => "UNKNOWN",
    }
}

// Вправа 4 (★★): запакувати кадр MAVLink 2.
//   [0] 0xFD  [1] len  [2] incompat_flags=0  [3] compat_flags=0  [4] seq  [5] sysid  [6] compid
//   [7..10] msgid (3 байти, little-endian)  [10..] payload  [далі] CRC (2 байти, молодший перший)
// Правила MAVLink 2:
//   - нулі В КІНЦІ payload відкидаються (але щонайменше 1 байт лишається): len зменшується;
//   - CRC рахується від байта [1] (len) до кінця payload, а потім ще crc_extra;
//   - стартовий байт 0xFD у CRC не входить.
// Підказка: let mut out = vec![0xFD, len, ...]; out.extend_from_slice(...).
fn pack_frame_v2(seq: u8, sysid: u8, compid: u8, msgid: u32, payload: &[u8], crc_extra: u8) -> Vec<u8> {
    let mut len = payload.len();
    while len > 1 && payload[len - 1] == 0 {
        len -= 1; // обрізаємо нулі в кінці
    }
    let id = msgid.to_le_bytes();
    let mut out = vec![0xFD, len as u8, 0, 0, seq, sysid, compid, id[0], id[1], id[2]];
    out.extend_from_slice(&payload[..len]);
    let crc = crc_accumulate(crc_extra, crc_x25(&out[1..]));
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

/// Розібраний кадр. payload — завжди 255 байтів: обрізані нулі «повертаємо».
struct Frame {
    len: u8,
    seq: u8,
    sysid: u8,
    compid: u8,
    msgid: u32,
    payload: [u8; 255],
}

// Вправа 5 (★★★): розібрати кадр MAVLink 2 з початку буфера buf.
// None, якщо: перший байт не 0xFD; байтів менше, ніж потрібно для такого len;
// incompat_flags не 0 (підписані кадри не розбираємо); msgid невідомий (crc_extra_for);
// CRC не збігається. Підказка: buf.get(..) повертає None замість паніки.
fn parse_frame_v2(buf: &[u8]) -> Option<Frame> {
    if buf.len() < 12 || buf[0] != 0xFD || buf[2] != 0 {
        return None;
    }
    let len = usize::from(buf[1]);
    let body = buf.get(..10 + len)?;
    let got = u16::from_le_bytes([*buf.get(10 + len)?, *buf.get(11 + len)?]);
    let msgid = u32::from_le_bytes([buf[7], buf[8], buf[9], 0]);
    let crc = crc_accumulate(crc_extra_for(msgid)?, crc_x25(&body[1..]));
    if crc != got {
        return None;
    }
    let mut payload = [0; 255];
    payload[..len].copy_from_slice(&body[10..]);
    Some(Frame { len: buf[1], seq: buf[4], sysid: buf[5], compid: buf[6], msgid, payload })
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

    // Наш HEARTBEAT (GCS, sysid 245, compid 190, seq 0) — як надрукував lesson03_connect --hex
    let hb_frame: [u8; 21] = [
        0xFD, 0x09, 0x00, 0x00, 0x00, 0xF5, 0xBE, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x08, 0x00, 0x04,
        0x03, 0x1B, 0x89,
    ];
    let hb_payload = &hb_frame[10..19];
    // HEARTBEAT автопілота: GUIDED (4), ARMED, seq 3
    let ap_frame: [u8; 21] = [
        0xFD, 0x09, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x02, 0x03, 0x81, 0x04,
        0x03, 0x22, 0xCC,
    ];
    // COMMAND_ACK(command 400 = ARM, result 0): з 10 байтів payload після обрізання лишилось 2
    let ack_frame: [u8; 14] = [0xFD, 0x02, 0x00, 0x00, 0x07, 0x01, 0x01, 0x4D, 0x00, 0x00, 0x90, 0x01, 0x42, 0xB1];
    // HEARTBEAT у форматі MAVLink 1 (0xFE): CRC від байта len до кінця payload + 50
    let v1_frame: [u8; 17] =
        [0xFE, 0x09, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x03, 0x01, 0x03, 0x03, 0x6E, 0x84];

    check(crc_x25(b"123456789") == 0x6F91, "1: CRC(\"123456789\") = 0x6F91");
    check(crc_accumulate(50, crc_x25(&hb_frame[1..19])) == 0x891B, "1: CRC нашого HEARTBEAT (з CRC_EXTRA 50) = 0x891B");
    check(crc_accumulate(50, crc_x25(&v1_frame[1..15])) == 0x846E, "1: CRC пакета MAVLink 1 = 0x846E");

    check(read_u32_le(&[0x78, 0x56, 0x34, 0x12]) == 0x1234_5678, "2: 78 56 34 12 -> 0x12345678");
    check(
        decode_heartbeat(&ap_frame[10..]) == HeartbeatInfo { custom_mode: 4, mav_type: 2, autopilot: 3, base_mode: 0x81 },
        "2: HEARTBEAT автопілота: режим 4, тип 2 (квадрокоптер), автопілот 3 (ArduPilot)",
    );

    check(is_armed(0x81) && !is_armed(0x01) && is_armed(0xFF) && !is_armed(0x7F), "3: біт ARMED (0x80)");
    check(
        copter_mode_name(4) == "GUIDED" && copter_mode_name(6) == "RTL" && copter_mode_name(9) == "LAND",
        "3: 4 GUIDED, 6 RTL, 9 LAND",
    );
    check(copter_mode_name(77) == "UNKNOWN", "3: 77 -> UNKNOWN");

    check(pack_frame_v2(0, 245, 190, 0, hb_payload, 50) == hb_frame, "4: наш HEARTBEAT байт у байт як у бібліотеки");
    let ack_payload = [0x90, 0x01, 0, 0, 0, 0, 0, 0, 0, 0];
    check(pack_frame_v2(7, 1, 1, 77, &ack_payload, 143) == ack_frame, "4: COMMAND_ACK — нулі в кінці обрізано (len 2)");
    let zeros = pack_frame_v2(0, 1, 1, 0, &[0; 9], 50);
    check(zeros.len() == 13 && zeros.get(1) == Some(&1), "4: payload з самих нулів -> лишається 1 байт");

    let f = parse_frame_v2(&ap_frame);
    check(
        f.is_some_and(|f| f.msgid == 0 && f.sysid == 1 && f.compid == 1 && f.seq == 3 && f.len == 9 && f.payload[6] == 0x81),
        "5: розібрано HEARTBEAT автопілота",
    );
    let f = parse_frame_v2(&ack_frame);
    check(
        f.is_some_and(|f| f.msgid == 77 && f.len == 2 && f.payload[..3] == [0x90, 0x01, 0]),
        "5: розібрано COMMAND_ACK (обрізані нулі повернуто)",
    );
    let mut broken = ap_frame;
    broken[10] = 0x05; // «завада»: режим 4 -> 5
    check(parse_frame_v2(&broken).is_none(), "5: зіпсований байт -> CRC не збігся");
    check(parse_frame_v2(&v1_frame).is_none(), "5: кадр MAVLink 1 (0xFE) — не наш формат");
    check(parse_frame_v2(&ap_frame[..15]).is_none(), "5: обрізаний кадр -> None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
