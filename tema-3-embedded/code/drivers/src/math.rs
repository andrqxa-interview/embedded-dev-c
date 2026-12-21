//! Формули навігації з уроку 10. У `no_std` немає `f32::atan2`, тому - функції з крейта `libm`.

use libm::{atan2f, powf, sqrtf};

const RAD_TO_DEG: f32 = 57.295_78;

/// Крен і тангаж (градуси) з акселерометра, коли дрон не прискорюється.
pub fn accel_angles(ax: f32, ay: f32, az: f32) -> (f32, f32) {
    let roll = atan2f(ay, az) * RAD_TO_DEG;
    let pitch = atan2f(-ax, sqrtf(ay * ay + az * az)) * RAD_TO_DEG;
    (roll, pitch)
}

/// Барометрична формула (міжнародна стандартна атмосфера), метри над точкою з тиском p0.
pub fn altitude_m(p: f32, p0: f32) -> f32 {
    44330.0 * (1.0 - powf(p / p0, 1.0 / 5.255))
}

/// Курс з магнітометра (модуль лежить горизонтально) + магнітне схилення, градуси 0..360.
pub fn heading_deg(x: f32, y: f32, declination: f32) -> f32 {
    let h = (atan2f(y, x) * RAD_TO_DEG + declination) % 360.0;
    if h < 0.0 { h + 360.0 } else { h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas() {
        let (roll, pitch) = accel_angles(-0.5, 0.0, 0.866_025_4);
        assert!(roll.abs() < 1e-4 && (pitch - 30.0).abs() < 0.01);
        assert!((altitude_m(1001.0, 1013.25) - 102.49).abs() < 0.05);
        assert!((heading_deg(1.0, 0.0, -8.0) - 352.0).abs() < 1e-4);
    }
}
