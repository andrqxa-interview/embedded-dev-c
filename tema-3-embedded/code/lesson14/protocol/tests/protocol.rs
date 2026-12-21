//! Тести протоколу: еталонний пакет перевіряє, що прошивка і приймач розуміють один формат.
use telemetry::*;

const F: Frame = Frame {
    seq: 1,
    time_ms: 123_456,
    roll_cdeg: -150,
    pitch_cdeg: 275,
    alt_cm: 15_230,
    lat_e7: 504_501_000,
    lon_e7: 305_234_000,
    sats: 9,
    flags: 7,
};

const EXPECTED: [u8; FRAME_LEN] = [
    0xAA, 0x55, 0x18, 0x01, 0x00, 0x40, 0xE2, 0x01, 0x00, 0x6A, 0xFF, 0x13, 0x01, 0x7E, 0x3B, 0x00,
    0x00, 0x08, 0x13, 0x12, 0x1E, 0x50, 0x80, 0x31, 0x12, 0x09, 0x07, 0x3E,
];

#[test]
fn todo1_crc8() {
    assert_eq!(crc8(b"123456789"), 0xF4, "crc8(\"123456789\") = 0xF4");
    assert_eq!(crc8(&[]), 0x00, "порожні дані -> 0");
    assert_eq!(crc8(&[0x01]), 0x07, "crc8([0x01]) = 0x07 (сам поліном)");
}

#[test]
fn todo2_moving_average() {
    let mut avg = MovingAverage::<4>::new();
    assert_eq!(avg.add(10.0), 10.0, "одне значення -> воно саме");
    avg.add(20.0);
    assert_eq!(avg.add(30.0), 20.0, "(10+20+30)/3 = 20");
    avg.add(40.0);
    assert_eq!(avg.add(50.0), 35.0, "буфер повний: (20+30+40+50)/4 = 35");
    avg.reset();
    assert_eq!(avg.add(7.0), 7.0, "після reset() усе з нуля");
}

#[test]
fn todo3_pack_frame() {
    let mut packet = pack_frame(&F);
    assert_eq!(packet, EXPECTED, "байти пакета збігаються з еталоном");
    packet[10] ^= 0x01; // "перешкода" змінила один біт
    assert_ne!(
        crc8(&packet[2..FRAME_LEN - 1]),
        packet[FRAME_LEN - 1],
        "зіпсований біт ловиться CRC"
    );
}

#[test]
fn todo4_format_csv() {
    let line = format_csv::<96>(&F).expect("вміщується в 96 байтів");
    assert_eq!(
        line,
        "TEL,1,123456,-150,275,15230,504501000,305234000,9,7*3A\n"
    );
    let extreme = Frame {
        seq: u16::MAX,
        time_ms: u32::MAX,
        roll_cdeg: i16::MIN,
        pitch_cdeg: i16::MAX,
        alt_cm: i32::MIN,
        lat_e7: -900_000_000,
        lon_e7: -1_800_000_000,
        sats: 0,
        flags: 0,
    };
    assert_eq!(
        format_csv::<96>(&extreme).as_deref(),
        Some("TEL,65535,4294967295,-32768,32767,-2147483648,-900000000,-1800000000,0,0*83\n"),
        "крайні значення типів"
    );
    assert!(format_csv::<20>(&F).is_none(), "малий буфер -> None");
}

#[test]
fn text_parser() {
    let ok = parse_text_line("TEL,1,123456,-150,275,15230,504501000,305234000,9,7*3A");
    assert_eq!(ok, Some(Ok(F)), "правильний рядок");
    let bad = parse_text_line("TEL,1,123456,-150,275,15230,504501000,305234000,9,7*3B");
    assert_eq!(bad, Some(Err(Corrupt)), "погана CRC");
    assert_eq!(
        parse_text_line("TEL,1,2,3*00"),
        Some(Err(Corrupt)),
        "мало полів"
    );
    assert_eq!(parse_text_line("Hello from Nucleo"), None, "не телеметрія");
}

#[test]
fn text_roundtrip() {
    let line = format_csv::<96>(&F).unwrap();
    assert_eq!(
        parse_text_line(line.trim_end()),
        Some(Ok(F)),
        "прошивка -> приймач без втрат"
    );
}

#[test]
fn binary_parser() {
    let mut bp = BinaryParser::new();
    for b in [0x12, 0xAA, 0x00] {
        assert_eq!(bp.feed(b), None, "сміття перед пакетом не заважає");
    }
    let r: Vec<_> = EXPECTED.iter().filter_map(|&b| bp.feed(b)).collect();
    assert_eq!(r, [Ok(F)], "пакет розібрано");
    let mut bad = EXPECTED;
    bad[12] ^= 0x40;
    let r: Vec<_> = bad.iter().filter_map(|&b| bp.feed(b)).collect();
    assert_eq!(r, [Err(Corrupt)], "зіпсований пакет відкинуто");
}
