// Урок 9. Автоматичний тест у SITL: сценарій -> перевірка кінцевого стану -> код виходу 0/1.
//
//   cargo run --bin lesson09_sitl_test                  — зліт, точка 40 м на північ, RTL, сів біля дому
//   cargo run --bin lesson09_sitl_test -- --battery     — «сідає батарея»: failsafe має сам увімкнути RTL
//   cargo run --bin lesson09_sitl_test -- --gps-loss    — «зник GPS»: автопілот має сам перейти в LAND
//   cargo run --bin lesson09_sitl_test -- --battery tcpout:127.0.0.1:5762
//
//   cargo run -q --bin lesson09_sitl_test && echo "МОЖНА ЗЛИВАТИ" || echo "ЗЛАМАНО"
//
// Правила: кожне очікування з тайм-аутом; після тесту повертаємо параметри як були.

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone};
use tema4::geo;
use tema4::link::DEFAULT_URL;

/// Кроки тесту: назва + пройдено чи ні.
#[derive(Default)]
struct Report {
    steps: Vec<(&'static str, bool)>,
}

impl Report {
    /// Записати крок; повертає `ok`, щоб писати `if !r.step("...", ok) { return; }`.
    fn step(&mut self, name: &'static str, ok: bool) -> bool {
        self.steps.push((name, ok));
        ok
    }

    fn print(&self) -> ExitCode {
        println!("\n===== ЗВІТ ТЕСТУ =====");
        for (name, ok) in &self.steps {
            println!("{} {name}", if *ok { "[OK]  " } else { "[FAIL]" });
        }
        // нічого не перевірили — це не «пройдено»
        let passed = !self.steps.is_empty() && self.steps.iter().all(|s| s.1);
        println!(
            "{}",
            if passed {
                "ТЕСТ ПРОЙДЕНО"
            } else {
                "ТЕСТ ПРОВАЛЕНО"
            }
        );
        if passed {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    }
}

/// Чиста логіка без MAVLink — її перевіряє вправа 1 уроку 9 без симулятора.
fn landed_near_home(distance_m: Option<f64>, armed: bool, max_error_m: f64) -> bool {
    !armed && distance_m.is_some_and(|d| d <= max_error_m)
}

/// Чекати, поки автопілот САМ перейде в режим `mode`.
fn wait_mode(d: &mut Drone, mode: CopterMode, timeout_s: u32) -> bool {
    for s in 0..timeout_s {
        println!(
            "  {s:2} с: режим {}, висота {:.1} м",
            tema4::drone::mode_name(d.custom_mode),
            d.rel_alt_m
        );
        if d.custom_mode == mode as u32 {
            return true;
        }
        if d.spin(1000).is_err() {
            return false;
        }
    }
    d.custom_mode == mode as u32
}

fn param(d: &mut Drone, name: &str) -> Option<f32> {
    d.param_get(name, 1000).ok().flatten()
}

fn set(d: &mut Drone, name: &str, value: f32) -> bool {
    d.param_set(name, value, 1000).unwrap_or(false)
}

/// Сценарій «сідає батарея»: напруга нижче BATT_LOW_VOLT -> failsafe -> RTL.
fn scenario_battery(d: &mut Drone, r: &mut Report) {
    let saved = (
        param(d, "BATT_FS_LOW_ACT"),
        param(d, "BATT_LOW_VOLT"),
        param(d, "SIM_BATT_VOLTAGE"),
    );
    let (Some(old_act), Some(old_low), Some(old_volt)) = saved else {
        r.step(
            "прочитано BATT_FS_LOW_ACT, BATT_LOW_VOLT, SIM_BATT_VOLTAGE",
            false,
        );
        return;
    };
    r.step(
        "прочитано BATT_FS_LOW_ACT, BATT_LOW_VOLT, SIM_BATT_VOLTAGE",
        true,
    );
    let configured = set(d, "BATT_FS_LOW_ACT", 2.0) && set(d, "BATT_LOW_VOLT", 10.5); // 2 = RTL
    if r.step("failsafe батареї налаштовано: < 10.5 В -> RTL", configured) {
        println!("«Розряджаємо» батарею: SIM_BATT_VOLTAGE = 10.0 В ...");
        if r.step(
            "напругу знижено (SIM_BATT_VOLTAGE = 10.0)",
            set(d, "SIM_BATT_VOLTAGE", 10.0),
        ) {
            r.step(
                "автопілот сам увімкнув RTL",
                wait_mode(d, CopterMode::Rtl, 60),
            );
            r.step("сів і вимкнув мотори", d.wait_disarmed(120).is_ok());
            r.step(
                "сів не далі 5 м від дому",
                landed_near_home(d.distance_from_home(), d.armed, 5.0),
            );
        }
    }
    // Прибираємо за собою: наступний тест має стартувати з тими самими умовами
    set(d, "SIM_BATT_VOLTAGE", old_volt);
    set(d, "BATT_LOW_VOLT", old_low);
    set(d, "BATT_FS_LOW_ACT", old_act);
}

/// Сценарій «зник GPS»: без позиції RTL неможливий -> автопілот має сісти (LAND).
fn scenario_gps_loss(d: &mut Drone, r: &mut Report) {
    // У старих версіях SITL — SIM_GPS_DISABLE=1, у нових — SIM_GPS1_ENABLE=0
    let (name, off, on) = if param(d, "SIM_GPS1_ENABLE").is_some() {
        ("SIM_GPS1_ENABLE", 0.0, 1.0)
    } else {
        ("SIM_GPS_DISABLE", 1.0, 0.0)
    };
    println!("Вимикаю GPS у симуляторі ({name}) ...");
    if !r.step("GPS вимкнено в симуляторі (SIM_GPS*)", set(d, name, off)) {
        println!("Параметра немає: цей сценарій працює лише в справжньому SITL.");
        let _ = d
            .set_mode(CopterMode::Land, 3000)
            .and_then(|()| d.wait_disarmed(120));
        return;
    }
    r.step(
        "автопілот сам перейшов у LAND",
        wait_mode(d, CopterMode::Land, 60),
    );
    r.step("сів і вимкнув мотори", d.wait_disarmed(120).is_ok());
    set(d, name, on); // GPS назад
}

/// Підготовка: підключення, позиція, GUIDED, ARM, зліт. Кожен крок — у звіт.
fn prepare(r: &mut Report, url: &str) -> Option<Drone> {
    let connected = Drone::connect(url);
    if !r.step("підключення до автопілота", connected.is_ok()) {
        return None;
    }
    let mut d = connected.ok()?;
    let _ = d.request_default_streams();
    println!("Чекаю позицію від EKF ...");
    // && зупиняється на першому false: далі кроки не виконуються
    let ready = r.step("EKF дав позицію", d.wait_position(90).is_ok())
        && r.step("режим GUIDED", d.set_mode(CopterMode::Guided, 3000).is_ok())
        && r.step("ARM", d.arm(15, 3000).is_ok())
        && r.step("зліт на 10 м", d.takeoff(10.0, 40).is_ok());
    if !ready {
        if d.armed {
            let _ = d
                .set_mode(CopterMode::Land, 3000)
                .and_then(|()| d.wait_disarmed(60));
        }
        return None;
    }
    Some(d)
}

fn main() -> ExitCode {
    let (mut battery, mut gps_loss) = (false, false);
    let mut url = DEFAULT_URL.to_string();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--battery" => battery = true,
            "--gps-loss" => gps_loss = true,
            _ => url = arg,
        }
    }

    let mut report = Report::default();
    let Some(mut d) = prepare(&mut report, &url) else {
        return report.print();
    };
    let target = geo::offset_m(d.home.expect("дім після ARM"), 40.0, 0.0);
    report.step(
        "політ до точки 40 м на північ",
        d.goto(target, 10.0, 2.0, 60).is_ok(),
    );

    if battery {
        scenario_battery(&mut d, &mut report);
    } else if gps_loss {
        scenario_gps_loss(&mut d, &mut report);
    } else {
        report.step("режим RTL", d.set_mode(CopterMode::Rtl, 3000).is_ok());
        report.step("сів і вимкнув мотори", d.wait_disarmed(120).is_ok());
        let err = d.distance_from_home();
        println!(
            "Відстань від дому після посадки: {:.1} м",
            err.unwrap_or(-1.0)
        );
        report.step(
            "сів не далі 5 м від дому",
            landed_near_home(err, d.armed, 5.0),
        );
    }
    report.print()
}
