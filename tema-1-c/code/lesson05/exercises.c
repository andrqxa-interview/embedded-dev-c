/* Урок 5. Вправи: умови, switch, логічні операції.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises -lm && ./exercises */
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

static int g_failed = 0;
static void check(bool ok, const char *name)
{
    if (ok) {
        printf("[OK]   %s\n", name);
    } else {
        printf("[FAIL] %s\n", name);
        g_failed++;
    }
}

/* Вправа 1 (★★): статус батареї за відсотком заряду.
   >= 50 -> "OK", 20..49 -> "LOW", 0..19 -> "CRITICAL".
   Значення поза 0..100 (помилка датчика) -> "INVALID". */
const char *battery_status(int percent)
{
    /* TODO */
    if (percent < 0 || percent > 100) {
        return "INVALID";
    }
    if (percent < 20) {
        return "CRITICAL";
    }
    if (percent < 50) {
        return "LOW";
    }
    return "OK";
}

/* Вправа 2 (★): чи можна злітати? Потрібно все одночасно:
   заряд щонайменше 30%, є GPS fix, мотори заармлені (armed == true). */
bool can_take_off(int battery, bool gps_fix, bool armed)
{
    /* TODO */
    if (battery > 29 && gps_fix && armed) {
        return true;
    }
    return false;
}

/* Вправа 3 (★★): назва режиму за символом команди (через switch).
   'S' -> "STABILIZE", 'L' -> "LOITER", 'R' -> "RTL", 'D' -> "LAND".
   Малі літери теж приймаються ('s', 'l', 'r', 'd'). Інше -> "UNKNOWN".
   Підказка: кілька case можуть іти підряд перед одним блоком коду. */
const char *mode_name(char command)
{
    /* TODO */
    switch (command) {
        case 'S':
        case 's': return "STABILIZE";
        case 'L':
        case 'l': return "LOITER";
        case 'R':
        case 'r': return "RTL";
        case 'D':
        case 'd': return "LAND";
        default: return "UNKNOWN";
    }
}

/* Вправа 4 (★★): чи висота в дозволеному коридорі: від min_alt до max_alt ВКЛЮЧНО. */
bool in_corridor(double altitude, double min_alt, double max_alt)
{
    /* TODO */
    return altitude >= min_alt && altitude <= max_alt;
}

/* Вправа 5 (★★★): максимальна дозволена швидкість, м/с.
   Базово 15 м/с. Вітер понад 10 м/с -> ліміт 8 м/с. Вночі (night == true) ліміт
   ще ділиться навпіл (від того, що вийшло). Вітер понад 15 м/с -> 0 (політ заборонено),
   незалежно від часу доби. */
double max_speed(double wind, bool night)
{
    const double BASE_SPEED = 15.0;
    const double WINDY_SPEED = 8.0;
    const double WINDY_WIND = 10.0;
    const double NO_FLY_WIND = 15.0;
    const double PROHIBIT_FLY = 0.0;

    if(wind > NO_FLY_WIND) return PROHIBIT_FLY;
    double limit = wind <= WINDY_WIND ? BASE_SPEED : WINDY_SPEED;
    if (night) {
        return limit / 2;
    }
    return limit;
}

int main(void)
{
    check(strcmp(battery_status(100), "OK") == 0, "battery_status(100) == OK");
    check(strcmp(battery_status(50), "OK") == 0, "battery_status(50) == OK (межа)");
    check(strcmp(battery_status(49), "LOW") == 0, "battery_status(49) == LOW");
    check(strcmp(battery_status(20), "LOW") == 0, "battery_status(20) == LOW (межа)");
    check(strcmp(battery_status(0), "CRITICAL") == 0, "battery_status(0) == CRITICAL");
    check(strcmp(battery_status(101), "INVALID") == 0, "battery_status(101) == INVALID");
    check(strcmp(battery_status(-5), "INVALID") == 0, "battery_status(-5) == INVALID");

    check(can_take_off(30, true, true), "can_take_off(30, fix, armed)");
    check(!can_take_off(29, true, true), "!can_take_off(29%)");
    check(!can_take_off(90, false, true), "!can_take_off(без GPS)");
    check(!can_take_off(90, true, false), "!can_take_off(не заармлено)");

    check(strcmp(mode_name('S'), "STABILIZE") == 0, "mode_name('S')");
    check(strcmp(mode_name('r'), "RTL") == 0, "mode_name('r')");
    check(strcmp(mode_name('D'), "LAND") == 0, "mode_name('D')");
    check(strcmp(mode_name('x'), "UNKNOWN") == 0, "mode_name('x') == UNKNOWN");

    check(in_corridor(50.0, 30.0, 120.0), "in_corridor(50, 30..120)");
    check(in_corridor(30.0, 30.0, 120.0) && in_corridor(120.0, 30.0, 120.0), "in_corridor на межах");
    check(!in_corridor(120.5, 30.0, 120.0), "!in_corridor(120.5)");
    check(!in_corridor(10.0, 30.0, 120.0), "!in_corridor(10)");

    check(fabs(max_speed(5.0, false) - 15.0) < 1e-9, "max_speed(вітер 5, день) == 15");
    check(fabs(max_speed(5.0, true) - 7.5) < 1e-9, "max_speed(вітер 5, ніч) == 7.5");
    check(fabs(max_speed(12.0, false) - 8.0) < 1e-9, "max_speed(вітер 12, день) == 8");
    check(fabs(max_speed(12.0, true) - 4.0) < 1e-9, "max_speed(вітер 12, ніч) == 4");
    check(fabs(max_speed(10.0, false) - 15.0) < 1e-9, "max_speed(вітер рівно 10) == 15");
    check(fabs(max_speed(16.0, true) - 0.0) < 1e-9, "max_speed(вітер 16) == 0");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
