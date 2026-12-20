// Інтеграційний тест: бачить бібліотеку лише "ззовні", як будь-який її користувач.

use drone::telemetry::{TelemetryFrame, format_frame, parse_frame};

#[test]
fn format_then_parse_gives_same_frame() {
    let frames = [
        TelemetryFrame {
            altitude: 120.5,
            battery: 87,
            gps_fix: true,
        },
        TelemetryFrame {
            altitude: -50.0,
            battery: 0,
            gps_fix: false,
        },
        TelemetryFrame {
            altitude: 999.9,
            battery: 100,
            gps_fix: true,
        },
    ];
    for f in frames {
        let line = format_frame(&f);
        assert_eq!(parse_frame(&line), Ok(f), "кадр {line:?}");
    }
}
