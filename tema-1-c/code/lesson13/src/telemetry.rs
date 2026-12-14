//! Текстовий кадр телеметрії: `ALT=120.5;BAT=87;GPS=1`. ТУТ ТВОЇ ВПРАВИ 1-4.
#![allow(unused_variables)] // прибери цей рядок, коли зробиш вправи

/// Один кадр телеметрії.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelemetryFrame {
    pub altitude: f64, // висота, м
    pub battery: u8,   // заряд, %
    pub gps_fix: bool, // чи є GPS fix
}

/// Чому кадр не вдалося розібрати.
#[derive(Debug, PartialEq)]
pub enum FrameError {
    Format, // поля не в тому порядку, немає поля, зайві символи
    BadAltitude,
    BadBattery,
    BadGps,
}

/// Буфер замалий для кадру.
#[derive(Debug, PartialEq)]
pub struct BufferTooSmall;

/// Вправа 1 (★): контрольна сума - XOR усіх байтів рядка (як у протоколі NMEA для GPS).
/// Оператор XOR - `^`, наприклад `sum ^= b`. Байти рядка - `text.bytes()`.
pub fn checksum(text: &str) -> u8 {
    // TODO
    255
}

/// Вправа 2 (★★): кадр у рядок "ALT=120.5;BAT=87;GPS=1".
/// Висота - рівно 1 знак після коми, GPS - 1 або 0.
pub fn format_frame(frame: &TelemetryFrame) -> String {
    // TODO: format!(...)
    String::new()
}

/// Вправа 2б (★★): те саме, але в буфер фіксованого розміру - як у прошивці без купи.
/// Влізло - Ok(кількість записаних байтів). Не влізло - Err(BufferTooSmall) і буфер не чіпати.
pub fn format_into(frame: &TelemetryFrame, buf: &mut [u8]) -> Result<usize, BufferTooSmall> {
    // TODO: використай format_frame, перевір довжину, copy_from_slice
    Err(BufferTooSmall)
}

/// Вправа 3 (★): правдоподібність: altitude від -50 до 1000 м, battery від 0 до 100 (включно).
pub fn is_frame_valid(frame: &TelemetryFrame) -> bool {
    // TODO
    false
}

/// Вправа 4 (★★★): розібрати рядок формату format_frame назад у кадр.
/// Поля - строго в порядку ALT, BAT, GPS. GPS - рівно "0" або "1".
/// Підказки: line.split(';') і .next() для кожного поля; field.strip_prefix("ALT=");
/// parse::<f64>() / parse::<u8>() з map_err; після GPS полів бути не повинно.
pub fn parse_frame(line: &str) -> Result<TelemetryFrame, FrameError> {
    // TODO
    Err(FrameError::Format)
}

#[cfg(test)]
mod tests {
    use super::*;

    const F1: TelemetryFrame = TelemetryFrame {
        altitude: 120.5,
        battery: 87,
        gps_fix: true,
    };

    #[test]
    fn checksum_works() {
        assert_eq!(checksum(""), 0);
        assert_eq!(checksum("A"), 65);
        assert_eq!(checksum("AB"), 65 ^ 66);
        assert_eq!(checksum("ALT=120.5;BAT=50;GPS=1"), 107);
    }

    #[test]
    fn format_frame_works() {
        assert_eq!(format_frame(&F1), "ALT=120.5;BAT=87;GPS=1");
        let zero = TelemetryFrame {
            altitude: 0.0,
            battery: 0,
            gps_fix: false,
        };
        assert_eq!(
            format_frame(&zero),
            "ALT=0.0;BAT=0;GPS=0",
            "один знак після коми"
        );
    }

    #[test]
    fn format_into_checks_size() {
        let mut buf = [0u8; 64];
        let n = format_into(&F1, &mut buf).expect("має влізти");
        assert_eq!(&buf[..n], b"ALT=120.5;BAT=87;GPS=1");
        let mut tiny = [0u8; 8];
        assert_eq!(format_into(&F1, &mut tiny), Err(BufferTooSmall));
        assert_eq!(tiny, [0u8; 8], "замалий буфер не змінено");
    }

    #[test]
    fn validity_edges() {
        assert!(is_frame_valid(&F1));
        assert!(is_frame_valid(&TelemetryFrame {
            altitude: -50.0,
            battery: 0,
            gps_fix: false
        }));
        assert!(is_frame_valid(&TelemetryFrame {
            altitude: 1000.0,
            battery: 100,
            gps_fix: false
        }));
        assert!(!is_frame_valid(&TelemetryFrame {
            altitude: 1000.1,
            ..F1
        }));
        assert!(!is_frame_valid(&TelemetryFrame { battery: 101, ..F1 }));
    }

    #[test]
    fn parse_good() {
        assert_eq!(parse_frame("ALT=120.5;BAT=87;GPS=1"), Ok(F1));
        let f = parse_frame("ALT=-2.0;BAT=5;GPS=0").unwrap();
        assert_eq!(
            f,
            TelemetryFrame {
                altitude: -2.0,
                battery: 5,
                gps_fix: false
            }
        );
    }

    #[test]
    fn parse_bad() {
        assert_eq!(parse_frame(""), Err(FrameError::Format));
        assert_eq!(parse_frame("BAT=87;ALT=1.0;GPS=1"), Err(FrameError::Format));
        assert_eq!(
            parse_frame("ALT=abc;BAT=87;GPS=1"),
            Err(FrameError::BadAltitude)
        );
        assert_eq!(
            parse_frame("ALT=1.0;BAT=8x;GPS=1"),
            Err(FrameError::BadBattery)
        );
        assert_eq!(parse_frame("ALT=1.0;BAT=87;GPS=2"), Err(FrameError::BadGps));
        assert_eq!(
            parse_frame("ALT=1.0;BAT=87;GPS=11"),
            Err(FrameError::BadGps)
        );
        assert_eq!(parse_frame("ALT=1.0;BAT=87"), Err(FrameError::Format));
        assert_eq!(
            parse_frame("ALT=1.0;BAT=87;GPS=1;X=5"),
            Err(FrameError::Format)
        );
    }
}
