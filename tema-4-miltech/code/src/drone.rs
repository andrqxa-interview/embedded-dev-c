//! Спільні «цеглинки» польоту поверх `link` (уроки 4–9 і проєкти).
//!
//! `Drone` зберігає ОСТАННІЙ відомий стан апарата, зібраний з повідомлень MAVLink:
//! HEARTBEAT (режим, ARM), GLOBAL_POSITION_INT (позиція), SYS_STATUS (батарея),
//! GPS_RAW_INT (супутники), COMMAND_ACK, PARAM_VALUE, STATUSTEXT.
//!
//! Головне правило: стан оновлюється лише тоді, коли ми читаємо повідомлення
//! (`poll` / `spin`). Замість `thread::sleep` у програмах — `d.spin(мс)`:
//! він і чекає, і обробляє все, що прийшло за цей час.
//! Кожна дія: надіслати команду -> чекати підтвердження -> перевірити телеметрією -> з тайм-аутом.

use std::fmt;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use mavlink::dialects::ardupilotmega::*;
use mavlink::{MavHeader, MessageData};

use crate::geo::{self, LatLon};
use crate::link::{LinkLost, MavLink};

/// Номери режимів ArduCopter (поле `custom_mode` у HEARTBEAT).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopterMode {
    Stabilize = 0,
    AltHold = 2,
    Auto = 3,
    Guided = 4,
    Loiter = 5,
    Rtl = 6,
    Land = 9,
    PosHold = 16,
    SmartRtl = 21,
}

/// Назва режиму ArduCopter за номером ("GUIDED", "RTL" ...) або "UNKNOWN".
pub fn mode_name(custom_mode: u32) -> &'static str {
    match custom_mode {
        0 => "STABILIZE",
        2 => "ALT_HOLD",
        3 => "AUTO",
        4 => "GUIDED",
        5 => "LOITER",
        6 => "RTL",
        9 => "LAND",
        16 => "POSHOLD",
        21 => "SMART_RTL",
        _ => "UNKNOWN",
    }
}

/// Назва результату команди: "ACCEPTED", "DENIED" ... або "немає відповіді".
pub fn result_name(result: Option<MavResult>) -> String {
    match result {
        Some(r) => format!("{r:?}")
            .trim_start_matches("MAV_RESULT_")
            .to_string(),
        None => "немає відповіді".to_string(),
    }
}

/// Чому не вдався крок польоту. Текст — для оператора.
#[derive(Debug, Clone, PartialEq)]
pub enum FlightError {
    LinkLost,
    NoHeartbeat,
    NoPosition,
    /// Команду не прийнято: `None` — автопілот не відповів зовсім.
    Rejected(MavCmd, Option<MavResult>),
    /// Не дочекалися: текст каже, чого саме.
    Timeout(&'static str),
}

impl fmt::Display for FlightError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::LinkLost => write!(f, "зв'язок з автопілотом розірвано"),
            Self::NoHeartbeat => write!(
                f,
                "автопілот не знайдено (немає HEARTBEAT). Чи запущено SITL?"
            ),
            Self::NoPosition => write!(
                f,
                "немає позиції від EKF. Подивись повідомлення PreArm у GCS"
            ),
            Self::Rejected(cmd, r) => write!(f, "{cmd:?}: відмова ({})", result_name(*r)),
            Self::Timeout(what) => write!(f, "не дочекалися: {what}"),
        }
    }
}

impl std::error::Error for FlightError {}

impl From<LinkLost> for FlightError {
    fn from(_: LinkLost) -> Self {
        Self::LinkLost
    }
}

pub type Flight<T = ()> = Result<T, FlightError>;

/// Кінець `main`: надрукувати помилку польоту (якщо є) і повернути код виходу 0 / 1.
pub fn finish(result: Flight) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("Помилка: {e}");
            ExitCode::FAILURE
        }
    }
}

pub struct Drone {
    pub link: MavLink,
    /// Друкувати STATUSTEXT від автопілота.
    pub print_text: bool,

    // HEARTBEAT автопілота
    pub have_heartbeat: bool,
    pub last_hb: Option<Instant>,
    pub custom_mode: u32,
    pub armed: bool,

    // GLOBAL_POSITION_INT: None, поки EKF не дав справжніх координат (не 0, 0)
    pub pos: Option<LatLon>,
    pub alt_amsl_m: f64, // над рівнем моря
    pub rel_alt_m: f64,  // над домом
    pub vn_m_s: f64,     // швидкість: північ, схід, ВНИЗ
    pub ve_m_s: f64,
    pub vd_m_s: f64,
    pub heading_deg: Option<f64>,

    // SYS_STATUS: None — автопілот не знає заряду
    pub battery_percent: Option<u8>,
    pub battery_v: Option<f64>,

    // GPS_RAW_INT
    pub gps_fix: u8, // 0-1 немає, 2 — 2D, 3 — 3D, 4+ — DGPS/RTK
    pub satellites: u8,

    /// Дім: позиція в момент ARM або з HOME_POSITION.
    pub home: Option<LatLon>,
    pub home_amsl_m: f64,

    // Відповідь на команду, яку ми зараз чекаємо
    ack_command: Option<MavCmd>,
    ack_result: Option<MavResult>,

    /// Останній PARAM_VALUE: ім'я, значення, тип.
    pub last_param: Option<(String, f32, MavParamType)>,
    pub last_text: String,
}

impl Drone {
    pub fn new(link: MavLink) -> Self {
        Self {
            link,
            print_text: true,
            have_heartbeat: false,
            last_hb: None,
            custom_mode: 0,
            armed: false,
            pos: None,
            alt_amsl_m: 0.0,
            rel_alt_m: 0.0,
            vn_m_s: 0.0,
            ve_m_s: 0.0,
            vd_m_s: 0.0,
            heading_deg: None,
            battery_percent: None,
            battery_v: None,
            gps_fix: 0,
            satellites: 0,
            home: None,
            home_amsl_m: 0.0,
            ack_command: None,
            ack_result: None,
            last_param: None,
            last_text: String::new(),
        }
    }

    /// Відкрити канал за адресою `url` і дочекатися HEARTBEAT автопілота (до 10 с).
    pub fn connect(url: &str) -> Flight<Self> {
        println!("Підключаюся до {url} ...");
        let link = MavLink::open(url).map_err(|e| {
            println!("Не вдалося підключитися: {e}");
            FlightError::NoHeartbeat
        })?;
        let mut d = Self::new(link);
        d.wait_heartbeat(10_000)?;
        println!("Автопілот знайдено (sysid {}).", d.link.target_sysid);
        Ok(d)
    }

    /// Чи це повідомлення від нашого автопілота (а не від іншої GCS чи камери)?
    fn is_autopilot(&self, h: &MavHeader) -> bool {
        h.system_id == u32::from(self.link.target_sysid)
            && h.component_id == self.link.target_compid
    }

    fn handle(&mut self, h: &MavHeader, msg: &MavMessage) {
        if let MavMessage::HEARTBEAT(hb) = msg {
            // HEARTBEAT шлють усі: GCS, камери, бортові комп'ютери. Нам потрібен саме автопілот.
            if hb.mavtype == MavType::MAV_TYPE_GCS
                || hb.autopilot == MavAutopilot::MAV_AUTOPILOT_INVALID
            {
                return;
            }
            if !self.have_heartbeat {
                self.link.target_sysid = h.system_id as u8; // запам'ятали, кому слати команди
                self.link.target_compid = h.component_id;
            }
            if self.is_autopilot(h) {
                self.have_heartbeat = true;
                self.last_hb = Some(Instant::now());
                self.custom_mode = hb.custom_mode;
                self.armed = hb
                    .base_mode
                    .contains(MavModeFlag::MAV_MODE_FLAG_SAFETY_ARMED);
            }
            return;
        }
        if !self.is_autopilot(h) {
            return;
        }
        match msg {
            MavMessage::GLOBAL_POSITION_INT(p) => {
                if p.lat == 0 && p.lon == 0 {
                    return; // EKF ще не знає, де ми: ArduPilot шле нулі
                }
                self.pos = Some(LatLon {
                    lat_deg: geo::e7_to_deg(p.lat),
                    lon_deg: geo::e7_to_deg(p.lon),
                });
                self.alt_amsl_m = f64::from(p.alt) / 1000.0; // мм -> м
                self.rel_alt_m = f64::from(p.relative_alt) / 1000.0;
                self.vn_m_s = f64::from(p.vx) / 100.0; // см/с -> м/с
                self.ve_m_s = f64::from(p.vy) / 100.0;
                self.vd_m_s = f64::from(p.vz) / 100.0;
                self.heading_deg = (p.hdg != u16::MAX).then(|| f64::from(p.hdg) / 100.0);
            }
            MavMessage::SYS_STATUS(s) => {
                self.battery_percent = u8::try_from(s.battery_remaining).ok(); // -1 -> None
                self.battery_v =
                    (s.voltage_battery != u16::MAX).then(|| f64::from(s.voltage_battery) / 1000.0);
            }
            MavMessage::GPS_RAW_INT(g) => {
                self.gps_fix = g.fix_type as u8;
                self.satellites = g.satellites_visible;
            }
            MavMessage::HOME_POSITION(hp) => {
                self.home = Some(LatLon {
                    lat_deg: geo::e7_to_deg(hp.latitude),
                    lon_deg: geo::e7_to_deg(hp.longitude),
                });
                self.home_amsl_m = f64::from(hp.altitude) / 1000.0;
            }
            MavMessage::COMMAND_ACK(a) if Some(a.command) == self.ack_command => {
                self.ack_result = Some(a.result);
            }
            MavMessage::PARAM_VALUE(pv) => {
                // CharArray::to_str зупиняється на першому '\0' або бере всі 16 байтів
                let name = pv.param_id.to_str().unwrap_or("").to_string();
                self.last_param = Some((name, pv.param_value, pv.param_type));
            }
            MavMessage::STATUSTEXT(t) => {
                self.last_text = t.text.to_str().unwrap_or("").to_string();
                if self.print_text {
                    println!("  [автопілот] {}", self.last_text);
                }
            }
            _ => {}
        }
    }

    /// Прочитати одне повідомлення (до `timeout`) і оновити стан. `Ok(false)` — тайм-аут.
    pub fn poll(&mut self, timeout: Duration) -> Result<bool, LinkLost> {
        match self.link.recv(timeout)? {
            Some((h, msg)) => {
                self.handle(&h, &msg);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Обробляти повідомлення протягом `ms` мілісекунд.
    pub fn spin(&mut self, ms: u64) -> Result<(), LinkLost> {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            self.poll(end.saturating_duration_since(Instant::now()))?;
        }
        Ok(())
    }

    /// Обробляти повідомлення, поки `done(&self)` не стане true, але не довше `ms`.
    /// Повертає, чи дочекалися.
    pub fn wait_until(&mut self, ms: u64, done: impl Fn(&Self) -> bool) -> Result<bool, LinkLost> {
        let end = Instant::now() + Duration::from_millis(ms);
        while !done(self) && Instant::now() < end {
            self.poll(Duration::from_millis(50))?;
        }
        Ok(done(self))
    }

    /// Чекати HEARTBEAT від автопілота.
    pub fn wait_heartbeat(&mut self, ms: u64) -> Flight {
        if self.wait_until(ms, |d| d.have_heartbeat)? {
            Ok(())
        } else {
            Err(FlightError::NoHeartbeat)
        }
    }

    /// Чи був HEARTBEAT за останні 3 секунди.
    pub fn link_ok(&self) -> bool {
        self.last_hb
            .is_some_and(|t| t.elapsed() < Duration::from_secs(3))
    }

    /// COMMAND_LONG з очікуванням COMMAND_ACK (до 3 спроб).
    /// Повертає результат або `None`, якщо відповіді немає.
    pub fn command(
        &mut self,
        command: MavCmd,
        params: [f32; 7],
        ms: u64,
    ) -> Result<Option<MavResult>, LinkLost> {
        for confirmation in 0..3 {
            let [param1, param2, param3, param4, param5, param6, param7] = params;
            self.ack_command = Some(command);
            self.ack_result = None;
            self.link
                .send(&MavMessage::COMMAND_LONG(COMMAND_LONG_DATA {
                    param1,
                    param2,
                    param3,
                    param4,
                    param5,
                    param6,
                    param7,
                    command,
                    target_system: self.link.target_sysid,
                    target_component: self.link.target_compid,
                    confirmation,
                }))?;
            if self.wait_until(ms, |d| d.ack_result.is_some())? {
                break;
            }
            // Відповіді немає (пакет загубився?) — повторюємо з confirmation + 1
        }
        self.ack_command = None;
        Ok(self.ack_result)
    }

    /// Те саме, але відмова — це помилка польоту.
    pub fn command_ok(&mut self, command: MavCmd, params: [f32; 7], ms: u64) -> Flight {
        match self.command(command, params, ms)? {
            Some(MavResult::MAV_RESULT_ACCEPTED) => Ok(()),
            r => Err(FlightError::Rejected(command, r)),
        }
    }

    /// Попросити автопілот надсилати повідомлення `msgid` з частотою `rate_hz`.
    pub fn request_interval(&mut self, msgid: u32, rate_hz: f64) -> Result<bool, LinkLost> {
        // param1 — номер повідомлення, param2 — інтервал у МІКРОСЕКУНДАХ (-1 = вимкнути)
        let interval_us = if rate_hz > 0.0 {
            (1e6 / rate_hz) as f32
        } else {
            -1.0
        };
        let r = self.command(
            MavCmd::MAV_CMD_SET_MESSAGE_INTERVAL,
            [msgid as f32, interval_us, 0.0, 0.0, 0.0, 0.0, 0.0],
            1000,
        )?;
        Ok(r == Some(MavResult::MAV_RESULT_ACCEPTED))
    }

    /// Типовий набір: позиція 4 Гц, батарея 1 Гц, GPS 1 Гц, дім раз на 5 с.
    pub fn request_default_streams(&mut self) -> Result<(), LinkLost> {
        let mut ok = self.request_interval(GLOBAL_POSITION_INT_DATA::ID, 4.0)?;
        ok &= self.request_interval(SYS_STATUS_DATA::ID, 1.0)?;
        ok &= self.request_interval(GPS_RAW_INT_DATA::ID, 1.0)?;
        self.request_interval(HOME_POSITION_DATA::ID, 0.2)?; // не всі автопілоти шлють
        if !ok {
            println!("Увага: автопілот не підтвердив частоту повідомлень");
        }
        Ok(())
    }

    /// Перемкнути режим (MAV_CMD_DO_SET_MODE) і дочекатися його в HEARTBEAT.
    pub fn set_mode(&mut self, mode: CopterMode, ms: u64) -> Flight {
        // param1 = «номер режиму в custom_mode», param2 = сам номер режиму ArduCopter
        let custom = MavModeFlag::MAV_MODE_FLAG_CUSTOM_MODE_ENABLED.bits() as f32;
        self.command_ok(
            MavCmd::MAV_CMD_DO_SET_MODE,
            [custom, mode as u32 as f32, 0.0, 0.0, 0.0, 0.0, 0.0],
            1000,
        )?;
        // ACK — «команду прийнято». Переконуємось, що режим справді змінився.
        if self.wait_until(ms, |d| d.custom_mode == mode as u32)? {
            Ok(())
        } else {
            Err(FlightError::Timeout("режим у HEARTBEAT"))
        }
    }

    /// Чекати, поки EKF дасть позицію.
    pub fn wait_position(&mut self, secs: u64) -> Flight {
        if self.wait_until(secs * 1000, |d| d.pos.is_some())? {
            Ok(())
        } else {
            Err(FlightError::NoPosition)
        }
    }

    /// ARM з повторами (EKF «прогрівається»). Запам'ятовує дім.
    pub fn arm(&mut self, attempts: u32, pause_ms: u64) -> Flight {
        for i in 1..=attempts {
            let r = self.command(
                MavCmd::MAV_CMD_COMPONENT_ARM_DISARM,
                [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                1500,
            )?;
            // ARM має з'явитися в HEARTBEAT
            if r == Some(MavResult::MAV_RESULT_ACCEPTED) && self.wait_until(2000, |d| d.armed)? {
                println!("ARM: успішно (спроба {i})");
                self.home = self.pos; // ArduPilot ставить дім у місці ARM
                self.home_amsl_m = self.alt_amsl_m;
                return Ok(());
            }
            println!("ARM: відмова ({}), спроба {i}/{attempts}", result_name(r));
            if i < attempts {
                self.spin(pause_ms)?;
            }
        }
        Err(FlightError::Rejected(
            MavCmd::MAV_CMD_COMPONENT_ARM_DISARM,
            None,
        ))
    }

    /// Зліт у GUIDED на `alt_m` над домом і очікування 95 % висоти.
    pub fn takeoff(&mut self, alt_m: f32, timeout_s: u32) -> Flight {
        self.command_ok(
            MavCmd::MAV_CMD_NAV_TAKEOFF,
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, alt_m],
            1500,
        )?;
        println!("Злітаю на {alt_m:.1} м ...");
        for _ in 0..timeout_s {
            println!("  висота {:.1} м", self.rel_alt_m);
            if self.rel_alt_m >= f64::from(alt_m) * 0.95 {
                println!("Висоту {alt_m:.1} м досягнуто.");
                return Ok(());
            }
            if !self.armed {
                println!("Мотори вимкнулися під час зльоту!");
                return Err(FlightError::Timeout("висота зльоту"));
            }
            self.spin(1000)?;
        }
        Err(FlightError::Timeout("висота зльоту"))
    }

    /// Надіслати ціль SET_POSITION_TARGET_GLOBAL_INT (висота над домом).
    pub fn send_goto(&mut self, target: LatLon, rel_alt_m: f32) -> Result<(), LinkLost> {
        // Беремо ЛИШЕ позицію: ігноруємо швидкості, прискорення, курс і швидкість курсу.
        let type_mask = PositionTargetTypemask::POSITION_TARGET_TYPEMASK_VX_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_VY_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_VZ_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_AX_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_AY_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_AZ_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_YAW_IGNORE
            | PositionTargetTypemask::POSITION_TARGET_TYPEMASK_YAW_RATE_IGNORE;
        self.link.send(&MavMessage::SET_POSITION_TARGET_GLOBAL_INT(
            SET_POSITION_TARGET_GLOBAL_INT_DATA {
                lat_int: geo::deg_to_e7(target.lat_deg),
                lon_int: geo::deg_to_e7(target.lon_deg),
                alt: rel_alt_m,
                type_mask,
                target_system: self.link.target_sysid,
                target_component: self.link.target_compid,
                coordinate_frame: MavFrame::MAV_FRAME_GLOBAL_RELATIVE_ALT, // висота — над ДОМОМ
                ..Default::default() // швидкості, прискорення, курс — нулі
            },
        ))
    }

    /// Політ у точку і очікування, поки відстань стане меншою за `radius_m`.
    pub fn goto(
        &mut self,
        target: LatLon,
        rel_alt_m: f32,
        radius_m: f64,
        timeout_s: u32,
    ) -> Flight {
        self.send_goto(target, rel_alt_m)?;
        for _ in 0..timeout_s {
            let dist = self
                .pos
                .map_or(f64::INFINITY, |p| geo::distance_m(p, target));
            println!("  до точки {dist:.1} м, висота {:.1} м", self.rel_alt_m);
            if dist <= radius_m {
                return Ok(());
            }
            if self.custom_mode != CopterMode::Guided as u32 {
                println!(
                    "Режим змінився на {} — політ до точки перервано",
                    mode_name(self.custom_mode)
                );
                return Err(FlightError::Timeout("точка (режим змінено)"));
            }
            self.spin(1000)?;
        }
        Err(FlightError::Timeout("точка маршруту"))
    }

    /// Чекати посадки й DISARM (друкує висоту раз на секунду).
    pub fn wait_disarmed(&mut self, timeout_s: u32) -> Flight {
        for _ in 0..timeout_s {
            if !self.armed {
                println!("Мотори вимкнено (DISARM).");
                return Ok(());
            }
            println!(
                "  висота {:.1} м, режим {}",
                self.rel_alt_m,
                mode_name(self.custom_mode)
            );
            self.spin(1000)?;
        }
        Err(FlightError::Timeout("DISARM після посадки"))
    }

    /// Чекати PARAM_VALUE з іменем `name` після запиту.
    fn wait_param(
        &mut self,
        name: &str,
        ms: u64,
        accept: impl Fn(f32) -> bool,
    ) -> Result<Option<f32>, LinkLost> {
        self.last_param = None;
        // Може прийти PARAM_VALUE іншого параметра (наприклад, для Mission Planner)
        let ok = self.wait_until(
            ms,
            |d| matches!(&d.last_param, Some((n, v, _)) if n == name && accept(*v)),
        )?;
        Ok(if ok {
            self.last_param.as_ref().map(|p| p.1)
        } else {
            None
        })
    }

    /// Прочитати параметр: PARAM_REQUEST_READ -> PARAM_VALUE. `None` — немає або не відповів.
    pub fn param_get(&mut self, name: &str, ms: u64) -> Result<Option<f32>, LinkLost> {
        if name.is_empty() || name.len() > 16 {
            return Ok(None);
        }
        for _ in 0..2 {
            self.link
                .send(&MavMessage::PARAM_REQUEST_READ(PARAM_REQUEST_READ_DATA {
                    param_index: -1, // -1: шукати за іменем, а не за номером
                    target_system: self.link.target_sysid,
                    target_component: self.link.target_compid,
                    param_id: name.into(), // &str -> CharArray<16>, решта — нулі
                }))?;
            if let Some(v) = self.wait_param(name, ms, |_| true)? {
                return Ok(Some(v));
            }
        }
        Ok(None)
    }

    /// Змінити параметр: PARAM_SET -> PARAM_VALUE з новим значенням (це і є підтвердження).
    pub fn param_set(&mut self, name: &str, value: f32, ms: u64) -> Result<bool, LinkLost> {
        // Спершу читаємо: так дізнаємося тип параметра і що він узагалі існує
        if self.param_get(name, ms)?.is_none() {
            return Ok(false);
        }
        let param_type = self
            .last_param
            .as_ref()
            .map_or(MavParamType::MAV_PARAM_TYPE_REAL32, |p| p.2);
        for _ in 0..2 {
            self.link.send(&MavMessage::PARAM_SET(PARAM_SET_DATA {
                param_value: value,
                target_system: self.link.target_sysid,
                target_component: self.link.target_compid,
                param_id: name.into(),
                param_type,
            }))?;
            if self
                .wait_param(name, ms, |v| (v - value).abs() < 1e-3)?
                .is_some()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Відстань від дому, м (`None`, якщо дому чи позиції ще немає).
    pub fn distance_from_home(&self) -> Option<f64> {
        Some(geo::distance_m(self.home?, self.pos?))
    }
}
