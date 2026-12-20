//! Канал MAVLink: TCP (SITL), UDP або serial (реальний дрон, Raspberry Pi).
//!
//! Один і той самий код програми працює і з симулятором, і з польотним контролером:
//!   "tcpout:127.0.0.1:5762"       — ArduPilot SITL, порт SERIAL1 (уроки 3–9)
//!   "serial:/dev/ttyAMA0:921600"  — UART Raspberry Pi -> TELEM2 контролера (урок 8)
//!   "serial:/dev/ttyACM0:115200"  — USB-кабель до контролера (швидкість для USB не важлива)
//!   "udpin:0.0.0.0:14550"         — слухати UDP (MAVProxy, mavlink-router)
//!
//! Назовні — лише «надіслати повідомлення» і «отримати повідомлення з тайм-аутом».
//! Байти розбирає і пакує крейт `mavlink`. Окремий потік читає з'єднання і кладе
//! повідомлення в канал (тема 1, урок 17), тож `recv` чекає з тайм-аутом на будь-якому
//! транспорті, а наш HEARTBEAT іде раз на секунду, навіть коли автопілот мовчить.

use std::fmt;
use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use mavlink::dialects::ardupilotmega::{
    HEARTBEAT_DATA, MavAutopilot, MavComponent, MavMessage, MavModeFlag, MavState, MavType,
};
use mavlink::error::MessageReadError;
use mavlink::{MavConnection, MavHeader, MavlinkVersion};

pub const DEFAULT_URL: &str = "tcpout:127.0.0.1:5762";

/// Наш sysid за замовчуванням: наземна станція курсу. 255 зазвичай зайнятий Mission Planner / QGC.
pub const GCS_SYSID: u8 = 245;
pub const GCS_COMPID: u8 = MavComponent::MAV_COMP_ID_MISSIONPLANNER as u8; // 190

/// Зв'язок розірвано: автопілот закрив з'єднання або зник порт.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkLost;

impl fmt::Display for LinkLost {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "зв'язок з автопілотом розірвано")
    }
}

impl std::error::Error for LinkLost {}

pub struct MavLink {
    conn: Arc<mavlink::Connection<MavMessage>>,
    rx: Receiver<(MavHeader, MavMessage)>,
    /// Хто ми в мережі MAVLink.
    pub sysid: u8,
    pub compid: u8,
    pub mav_type: MavType,
    /// Кому надсилаємо команди: дізнаємось з першого HEARTBEAT автопілота.
    pub target_sysid: u8,
    pub target_compid: u8,
    last_hb_sent: Option<Instant>,
    pub msgs_received: u64,
    pub msgs_sent: u64,
}

impl MavLink {
    /// Відкрити канал за адресою `url` (формат крейта mavlink, див. вище).
    pub fn open(url: &str) -> std::io::Result<Self> {
        let mut conn = mavlink::connect::<MavMessage>(url)?;
        conn.set_protocol_version(MavlinkVersion::V2); // шлемо MAVLink 2 ...
        conn.set_allow_recv_any_version(true); // ... а приймаємо і MAVLink 1
        let conn = Arc::new(conn);

        let (tx, rx) = mpsc::channel();
        let reader = Arc::clone(&conn);
        thread::spawn(move || {
            loop {
                match reader.recv() {
                    Ok(msg) => {
                        if tx.send(msg).is_err() {
                            return; // MavLink знищено — потік більше не потрібен
                        }
                    }
                    // Тайм-аут читання сокета: даних поки немає, читаємо далі
                    Err(MessageReadError::Io(e))
                        if matches!(
                            e.kind(),
                            ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                        ) => {}
                    // Обрив: виходимо, tx знищується, і recv() побачить Disconnected
                    Err(MessageReadError::Io(_)) => return,
                    // Зіпсований або невідомий пакет — пропускаємо
                    Err(_) => {}
                }
            }
        });

        Ok(Self {
            conn,
            rx,
            sysid: GCS_SYSID,
            compid: GCS_COMPID,
            mav_type: MavType::MAV_TYPE_GCS,
            target_sysid: 1, // типовий sysid автопілота; уточнимо з HEARTBEAT
            target_compid: MavComponent::MAV_COMP_ID_AUTOPILOT1 as u8,
            last_hb_sent: None,
            msgs_received: 0,
            msgs_sent: 0,
        })
    }

    /// Змінити наші sysid/compid/тип (наприклад, для бортового комп'ютера).
    pub fn set_identity(&mut self, sysid: u8, compid: u8, mav_type: MavType) {
        self.sysid = sysid;
        self.compid = compid;
        self.mav_type = mav_type;
    }

    /// Надіслати повідомлення від нашого імені.
    pub fn send(&mut self, msg: &MavMessage) -> Result<(), LinkLost> {
        let header = MavHeader {
            system_id: self.sysid.into(),
            component_id: self.compid,
            sequence: 0,
        };
        self.conn.send(&header, msg).map_err(|_| LinkLost)?; // sequence рахує сам крейт
        self.msgs_sent += 1;
        Ok(())
    }

    /// Надіслати наш HEARTBEAT, якщо від попереднього минула секунда.
    pub fn heartbeat_tick(&mut self) -> Result<(), LinkLost> {
        if self
            .last_hb_sent
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return Ok(());
        }
        self.last_hb_sent = Some(Instant::now());
        // GCS / бортовий комп'ютер: автопілота в нас немає, режимів теж, стан «активний».
        self.send(&MavMessage::HEARTBEAT(HEARTBEAT_DATA {
            custom_mode: 0,
            mavtype: self.mav_type,
            autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
            base_mode: MavModeFlag::empty(),
            system_status: MavState::MAV_STATE_ACTIVE,
            mavlink_version: 3,
        }))
    }

    /// Отримати одне повідомлення, чекаючи не довше `timeout`.
    /// `Ok(Some(..))` — є повідомлення, `Ok(None)` — тайм-аут, `Err(LinkLost)` — обрив.
    /// Попутно раз на секунду надсилає наш HEARTBEAT.
    pub fn recv(&mut self, timeout: Duration) -> Result<Option<(MavHeader, MavMessage)>, LinkLost> {
        let deadline = Instant::now() + timeout;
        loop {
            self.heartbeat_tick()?;
            let left = deadline.saturating_duration_since(Instant::now());
            // Прокидаємось хоч раз на 200 мс, щоб слати HEARTBEAT вчасно
            match self.rx.recv_timeout(left.min(Duration::from_millis(200))) {
                Ok(msg) => {
                    self.msgs_received += 1;
                    return Ok(Some(msg));
                }
                Err(RecvTimeoutError::Timeout) if left.is_zero() => return Ok(None),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Err(LinkLost),
            }
        }
    }
}
