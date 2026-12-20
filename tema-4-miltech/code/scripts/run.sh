#!/usr/bin/env bash
# Зібрати і запустити одну програму теми 4 (те саме, що cargo run -q --bin <ціль> -- ...).
#
#   ./scripts/run.sh <ціль> [аргументи програми...]
#   ./scripts/run.sh lesson03_connect
#   ./scripts/run.sh lesson04_telemetry tcpout:127.0.0.1:5762
#   ./scripts/run.sh lesson04_telemetry serial:/dev/ttyAMA0:921600     (Raspberry Pi, урок 8)
#   ./scripts/run.sh lesson07_params WPNAV_SPEED 800
#   ./scripts/run.sh lesson09_sitl_test --battery
set -e

if [ $# -lt 1 ]; then
    echo "Використання: $0 <ціль> [аргументи...]"
    echo "Цілі: lesson03_connect lesson04_telemetry lesson05_takeoff_land lesson05_goto"
    echo "      lesson06_route lesson06_geofence_check lesson06_mission_upload"
    echo "      lesson07_params lesson09_sitl_test"
    echo "      lesson04_dashboard_todo lesson06_battery_rtl_todo"
    exit 1
fi

TARGET="$1"
shift

# Папка code/ (на рівень вище за scripts/), хоч звідки запустили скрипт
cd "$(dirname "${BASH_SOURCE[0]}")/.."
cargo build -q --bin "$TARGET"
echo "=== Запускаю $TARGET $* ==="
exec cargo run -q --bin "$TARGET" -- "$@"
