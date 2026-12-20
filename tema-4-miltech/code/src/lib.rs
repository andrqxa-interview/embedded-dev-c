//! Тема 4: спільний код усіх програм — канал MAVLink, геометрія, кроки польоту.
//!
//! Програми уроків лежать у `src/bin/` і запускаються так:
//!   cargo run --bin lesson04_telemetry -- tcpout:127.0.0.1:5762
pub mod drone;
pub mod geo;
pub mod link;

/// Повідомлення діалекту ArduPilot (усі стандартні `common` + специфічні для ArduPilot).
pub use mavlink::dialects::ardupilotmega as mav;
