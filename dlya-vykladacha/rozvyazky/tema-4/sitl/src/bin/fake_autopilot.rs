// Імітатор автопілота для викладача: перевірити програми теми 4 без ArduPilot SITL.
//
//   cargo run --bin fake_autopilot -- [--speedup 5] [--port 5762]
//
// Слухає TCP 127.0.0.1:5762 як SERIAL1 у SITL, приймає одного клієнта і завершується, коли
// той відключиться. Уміє: HEARTBEAT, SET_MESSAGE_INTERVAL, режими, ARM, зліт, політ у точку,
// LAND, RTL, параметри, failsafe батареї і втрати GPS, завантаження місії (виконання AUTO — НЕМАЄ,
// це перевіряйте в SITL).
// Фізика груба: швидкості сталі, без вітру й інерції. Це не заміна SITL, а перевірка логіки.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use mavlink::{MavConnection, MavHeader, MessageData};
use tema4::geo::{self, LatLon};
use tema4::mav::*;

const HOME: LatLon = LatLon {
    lat_deg: 50.4501,
    lon_deg: 30.5234,
};
const HOME_AMSL_M: f64 = 180.0;
const TICK: Duration = Duration::from_millis(100);

struct Sim {
    speedup: f64,
    t0: Instant,
    mode: u32,
    armed: bool,
    pos: LatLon,
    alt_m: f64,
    target: Option<(LatLon, f64)>,
    vel_ne: (f64, f64),
    vz: f64,
    battery: f64,
    gps_ok: bool,
    params: HashMap<String, f32>,
    intervals: HashMap<u32, (f64, f64)>, // msgid -> (інтервал, с; коли наступне)
    texts: Vec<String>,
}

impl Sim {
    fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64() * self.speedup
    }

    fn param(&self, name: &str) -> f32 {
        self.params.get(name).copied().unwrap_or(0.0)
    }

    fn voltage(&self) -> f64 {
        let sim = f64::from(self.param("SIM_BATT_VOLTAGE"));
        sim.min(10.5 + 2.1 * self.battery / 100.0)
    }

    fn on_command(&mut self, c: &COMMAND_LONG_DATA) -> MavResult {
        use MavResult::*;
        match c.command {
            MavCmd::MAV_CMD_SET_MESSAGE_INTERVAL => {
                let id = c.param1 as u32;
                if c.param2 < 0.0 {
                    self.intervals.remove(&id);
                } else {
                    let s = if c.param2 == 0.0 {
                        1.0
                    } else {
                        f64::from(c.param2) / 1e6
                    };
                    self.intervals.insert(id, (s, 0.0));
                }
                MAV_RESULT_ACCEPTED
            }
            MavCmd::MAV_CMD_DO_SET_MODE => {
                let m = c.param2 as u32;
                if !matches!(m, 0 | 2 | 3 | 4 | 5 | 6 | 9 | 16 | 21) {
                    return MAV_RESULT_DENIED;
                }
                if self.mode == 4 && m != 4 {
                    self.target = None;
                }
                self.mode = m;
                MAV_RESULT_ACCEPTED
            }
            MavCmd::MAV_CMD_COMPONENT_ARM_DISARM => {
                if c.param1 == 0.0 {
                    self.armed = false;
                    return MAV_RESULT_ACCEPTED;
                }
                if self.now() < 8.0 {
                    self.texts.push("PreArm: EKF not started".into());
                    return MAV_RESULT_FAILED;
                }
                self.armed = true;
                self.texts.push("Arming motors".into());
                MAV_RESULT_ACCEPTED
            }
            MavCmd::MAV_CMD_NAV_TAKEOFF => {
                if !self.armed || self.mode != 4 {
                    return MAV_RESULT_FAILED;
                }
                self.target = Some((self.pos, f64::from(c.param7)));
                MAV_RESULT_ACCEPTED
            }
            _ => MAV_RESULT_UNSUPPORTED,
        }
    }

    fn step(&mut self, dt: f64) {
        self.vel_ne = (0.0, 0.0);
        self.vz = 0.0;
        if !self.armed {
            return;
        }
        self.battery = (self.battery - 0.5 * dt).max(0.0);
        if self.mode != 6 && self.mode != 9 {
            let fs = self.param("BATT_FS_LOW_ACT");
            if fs > 0.0 && self.voltage() < f64::from(self.param("BATT_LOW_VOLT")) {
                self.texts.push("Battery 1 is low".into());
                self.mode = if fs == 2.0 { 6 } else { 9 };
            }
            if !self.gps_ok {
                self.texts.push("EKF Failsafe: changed to LAND Mode".into());
                self.mode = 9;
            }
        }
        let (goal, goal_alt, speed) = match self.mode {
            4 => match self.target {
                Some((p, a)) => (p, a, f64::from(self.param("WPNAV_SPEED")) / 100.0),
                None => (self.pos, self.alt_m, 0.0),
            },
            6 => {
                let rtl_alt = f64::from(self.param("RTL_ALT")) / 100.0;
                let d = geo::distance_m(self.pos, HOME);
                if d > 1.0 && self.alt_m < rtl_alt - 0.5 {
                    (self.pos, rtl_alt, 0.0)
                } else if d > 1.0 {
                    (
                        HOME,
                        self.alt_m.max(rtl_alt),
                        f64::from(self.param("WPNAV_SPEED")) / 100.0,
                    )
                } else {
                    (HOME, 0.0, 0.0)
                }
            }
            9 => (self.pos, 0.0, 0.0),
            _ => (self.pos, self.alt_m, 0.0),
        };
        let local = geo::to_local_m(self.pos, goal);
        let dist = local.north_m.hypot(local.east_m);
        let step = (speed * dt).min(dist);
        if dist > 0.01 && step > 0.0 {
            let (n, e) = (local.north_m / dist * step, local.east_m / dist * step);
            self.pos = geo::offset_m(self.pos, n, e);
            self.vel_ne = (n / dt, e / dt);
        }
        let dz = goal_alt - self.alt_m;
        let vmax = if dz > 0.0 { 2.5 } else { 1.0 };
        let dzs = dz.clamp(-vmax * dt, vmax * dt);
        self.alt_m += dzs;
        self.vz = -dzs / dt;
        if (self.mode == 9 || self.mode == 6) && self.alt_m <= 0.05 && goal_alt == 0.0 {
            self.alt_m = 0.0;
            self.armed = false;
            self.target = None;
            self.texts.push("Land complete".into());
            self.texts.push("Disarming motors".into());
        }
    }

    fn message(&self, id: u32) -> Option<MavMessage> {
        let ms = (self.now() * 1000.0) as u32;
        Some(match id {
            GLOBAL_POSITION_INT_DATA::ID => {
                MavMessage::GLOBAL_POSITION_INT(GLOBAL_POSITION_INT_DATA {
                    time_boot_ms: ms,
                    lat: geo::deg_to_e7(self.pos.lat_deg),
                    lon: geo::deg_to_e7(self.pos.lon_deg),
                    alt: ((HOME_AMSL_M + self.alt_m) * 1000.0) as i32,
                    relative_alt: (self.alt_m * 1000.0) as i32,
                    vx: (self.vel_ne.0 * 100.0) as i16,
                    vy: (self.vel_ne.1 * 100.0) as i16,
                    vz: (self.vz * 100.0) as i16,
                    hdg: 0,
                })
            }
            SYS_STATUS_DATA::ID => MavMessage::SYS_STATUS(SYS_STATUS_DATA {
                voltage_battery: (self.voltage() * 1000.0) as u16,
                current_battery: if self.armed { 1500 } else { 50 },
                battery_remaining: self.battery.round() as i8,
                ..Default::default()
            }),
            GPS_RAW_INT_DATA::ID => MavMessage::GPS_RAW_INT(GPS_RAW_INT_DATA {
                lat: geo::deg_to_e7(self.pos.lat_deg),
                lon: geo::deg_to_e7(self.pos.lon_deg),
                fix_type: if self.gps_ok {
                    GpsFixType::GPS_FIX_TYPE_RTK_FIXED
                } else {
                    GpsFixType::GPS_FIX_TYPE_NO_FIX
                },
                satellites_visible: if self.gps_ok { 14 } else { 0 },
                ..Default::default()
            }),
            HOME_POSITION_DATA::ID => MavMessage::HOME_POSITION(HOME_POSITION_DATA {
                latitude: geo::deg_to_e7(HOME.lat_deg),
                longitude: geo::deg_to_e7(HOME.lon_deg),
                altitude: (HOME_AMSL_M * 1000.0) as i32,
                ..Default::default()
            }),
            _ => return None,
        })
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |flag: &str, default: f64| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let speedup = arg("--speedup", 1.0);
    let port = arg("--port", 5762.0) as u16;

    let params: HashMap<String, f32> = [
        ("WPNAV_SPEED", 500.0),
        ("RTL_ALT", 1500.0),
        ("LAND_SPEED", 50.0),
        ("DISARM_DELAY", 10.0),
        ("FENCE_ENABLE", 0.0),
        ("FENCE_TYPE", 7.0),
        ("FENCE_RADIUS", 300.0),
        ("FENCE_ALT_MAX", 100.0),
        ("BATT_CAPACITY", 5200.0),
        ("BATT_LOW_VOLT", 0.0),
        ("BATT_FS_LOW_ACT", 0.0),
        ("FS_GCS_ENABLE", 0.0),
        ("SCR_ENABLE", 0.0),
        ("SIM_BATT_VOLTAGE", 12.6),
        ("SIM_WIND_SPD", 0.0),
        ("SIM_GPS1_ENABLE", 1.0),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();

    println!("Імітатор: чекаю клієнта на tcp 127.0.0.1:{port}, speedup {speedup}");
    let conn = Arc::new(
        mavlink::connect::<MavMessage>(&format!("tcpin:127.0.0.1:{port}")).expect("tcpin"),
    );
    println!("Клієнт підключився");
    let (tx, rx) = mpsc::channel();
    let reader = Arc::clone(&conn);
    thread::spawn(move || {
        while let Ok(m) = reader.recv() {
            if tx.send(m).is_err() {
                return;
            }
        }
    });

    let mut sim = Sim {
        speedup,
        t0: Instant::now(),
        mode: 0,
        armed: false,
        pos: HOME,
        alt_m: 0.0,
        target: None,
        vel_ne: (0.0, 0.0),
        vz: 0.0,
        battery: 100.0,
        gps_ok: true,
        params,
        intervals: HashMap::new(),
        texts: Vec::new(),
    };
    let me = MavHeader {
        system_id: 1,
        component_id: 1,
        sequence: 0,
    };
    let send = |m: &MavMessage| conn.send(&me, m).is_ok();
    let mut next_hb = 0.0;
    let mut mission_count = None; // скільки пунктів місії чекаємо
    let mut last = sim.now();

    loop {
        // 1. Вхідні повідомлення
        loop {
            match rx.try_recv() {
                Ok((h, msg)) => {
                    if h.system_id == 1 {
                        continue;
                    }
                    match msg {
                        MavMessage::COMMAND_LONG(c) => {
                            let result = sim.on_command(&c);
                            for text in std::mem::take(&mut sim.texts) {
                                send(&status_text(&text)); // як ArduPilot: спершу причина, потім ACK
                            }
                            send(&MavMessage::COMMAND_ACK(COMMAND_ACK_DATA {
                                command: c.command,
                                result,
                            }));
                        }
                        MavMessage::SET_POSITION_TARGET_GLOBAL_INT(t)
                            if sim.mode == 4 && sim.armed =>
                        {
                            let p = LatLon {
                                lat_deg: geo::e7_to_deg(t.lat_int),
                                lon_deg: geo::e7_to_deg(t.lon_int),
                            };
                            sim.target = Some((p, f64::from(t.alt)));
                        }
                        MavMessage::MISSION_COUNT(m) => {
                            mission_count = Some(m.count);
                            send(&mission_request(0));
                        }
                        MavMessage::MISSION_ITEM_INT(it) if mission_count.is_some() => {
                            if Some(it.seq + 1) == mission_count {
                                mission_count = None;
                                send(&MavMessage::MISSION_ACK(MISSION_ACK_DATA {
                                    target_system: 245,
                                    target_component: 190,
                                    mavtype: MavMissionResult::MAV_MISSION_ACCEPTED,
                                }));
                            } else {
                                send(&mission_request(it.seq + 1));
                            }
                        }
                        MavMessage::PARAM_REQUEST_READ(r) => {
                            let name = r.param_id.to_str().unwrap_or("").to_string();
                            if let Some(&v) = sim.params.get(&name) {
                                send(&param_value(&name, v));
                            }
                        }
                        MavMessage::PARAM_SET(s) => {
                            let name = s.param_id.to_str().unwrap_or("").to_string();
                            if sim.params.contains_key(&name) {
                                sim.params.insert(name.clone(), s.param_value);
                                if name == "SIM_GPS1_ENABLE" {
                                    sim.gps_ok = s.param_value != 0.0;
                                }
                                send(&param_value(&name, s.param_value));
                            }
                        }
                        _ => {}
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    println!("Клієнт відключився");
                    return;
                }
            }
        }
        // 2. Фізика
        let now = sim.now();
        sim.step(now - last);
        last = now;
        // 3. Вихідні повідомлення
        for text in std::mem::take(&mut sim.texts) {
            send(&status_text(&text));
        }
        if now >= next_hb {
            next_hb = now + 1.0;
            let mut base_mode = MavModeFlag::MAV_MODE_FLAG_CUSTOM_MODE_ENABLED;
            if sim.armed {
                base_mode |= MavModeFlag::MAV_MODE_FLAG_SAFETY_ARMED;
            }
            if !send(&MavMessage::HEARTBEAT(HEARTBEAT_DATA {
                custom_mode: sim.mode,
                mavtype: MavType::MAV_TYPE_QUADROTOR,
                autopilot: MavAutopilot::MAV_AUTOPILOT_ARDUPILOTMEGA,
                base_mode,
                system_status: if sim.armed {
                    MavState::MAV_STATE_ACTIVE
                } else {
                    MavState::MAV_STATE_STANDBY
                },
                mavlink_version: 3,
            })) {
                return;
            }
        }
        let due: Vec<u32> = sim
            .intervals
            .iter()
            .filter(|(_, (_, t))| now >= *t)
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            if let Some(m) = sim.message(id) {
                send(&m);
            }
            let e = sim.intervals.get_mut(&id).expect("є");
            e.1 = now + e.0;
        }
        thread::sleep(TICK);
    }
}

fn mission_request(seq: u16) -> MavMessage {
    MavMessage::MISSION_REQUEST_INT(MISSION_REQUEST_INT_DATA {
        seq,
        target_system: 245,
        target_component: 190,
    })
}

fn status_text(text: &str) -> MavMessage {
    MavMessage::STATUSTEXT(STATUSTEXT_DATA {
        severity: MavSeverity::MAV_SEVERITY_INFO,
        text: text.into(),
    })
}

fn param_value(name: &str, v: f32) -> MavMessage {
    MavMessage::PARAM_VALUE(PARAM_VALUE_DATA {
        param_value: v,
        param_count: 1,
        param_index: 0,
        param_id: name.into(),
        param_type: MavParamType::MAV_PARAM_TYPE_REAL32,
    })
}
