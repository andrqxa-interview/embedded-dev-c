#!/usr/bin/env bash
# Запустити ArduPilot SITL (квадрокоптер) напряму бінарником, без sim_vehicle.py.
#
#   ./scripts/run_sitl.sh
#   SPEEDUP=2 ./scripts/run_sitl.sh                 — симуляція вдвічі швидше
#   WIPE=1 ./scripts/run_sitl.sh                    — скинути всі параметри до заводських
#   HOME_LOC=50.4501,30.5234,180,0 ./scripts/run_sitl.sh   — інша точка дому (lat,lon,alt,курс)
#
# Змінні середовища:
#   ARDUPILOT_DIR  — де лежить ArduPilot (за замовчуванням ~/ardupilot)
#   SPEEDUP        — множник швидкості симуляції (за замовчуванням 1)
#   WIPE           — 1 = стерти збережені параметри (eeprom.bin)
#   HOME_LOC       — точка дому "lat,lon,alt,heading"
#
# Порти:
#   TCP 5760 (SERIAL0) — Mission Planner / QGroundControl.  SITL ЧЕКАЄ на це підключення!
#   TCP 5762 (SERIAL1) — наша програма на Rust (tcpout:127.0.0.1:5762)
set -e

ARDUPILOT_DIR="${ARDUPILOT_DIR:-$HOME/ardupilot}"
SPEEDUP="${SPEEDUP:-1}"
WIPE="${WIPE:-0}"
HOME_LOC="${HOME_LOC:-50.4501,30.5234,180,0}"

BIN="$ARDUPILOT_DIR/build/sitl/bin/arducopter"
DEFAULTS="$ARDUPILOT_DIR/Tools/autotest/default_params/copter.parm"

if [ ! -x "$BIN" ]; then
    echo "Не знайдено $BIN"
    echo "Збери ArduPilot (урок 2):  cd $ARDUPILOT_DIR && ./waf configure --board sitl && ./waf copter"
    exit 1
fi

# SITL зберігає параметри (eeprom.bin), логи і шукає Lua-скрипти (папка scripts/)
# у ПОТОЧНІЙ папці. Тому запускаємо його з окремої робочої папки.
WORK_DIR="${SITL_WORK_DIR:-$HOME/sitl-copter}"
mkdir -p "$WORK_DIR"
cd "$WORK_DIR"

EXTRA_ARGS=()
if [ "$WIPE" = "1" ]; then
    EXTRA_ARGS+=("--wipe")
fi

echo "SITL: $BIN"
echo "Робоча папка: $WORK_DIR (сюди клади scripts/*.lua)"
echo "Дім: $HOME_LOC, speedup: $SPEEDUP"
echo "Підключи Mission Planner / QGC до TCP 127.0.0.1:5760, програму на Rust — до tcpout:127.0.0.1:5762"

exec "$BIN" --model quad --speedup "$SPEEDUP" --home "$HOME_LOC" \
    --defaults "$DEFAULTS" "${EXTRA_ARGS[@]}"
