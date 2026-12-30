/* Урок 9. Вправи: структури, enum і "об'єкти" в стилі C.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises -lm && ./exercises */
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "geo.h"

static int g_failed = 0;
static void check(bool ok, const char *name) {
    if (ok) {
        printf("[OK]   %s\n", name);
    } else {
        printf("[FAIL] %s\n", name);
        g_failed++;
    }
}

// /* Точка на плоскій локальній карті, координати в метрах */
// typedef struct {
//     double x;
//     double y;
// } Point2D;

// /* Вправа 1 (★): відстань між двома точками (теорема Піфагора, sqrt з <math.h>). */
// double point_distance(Point2D a, Point2D b)
// {
//     /* TODO */
//     (void)a;
//     (void)b;
//     return -1.0;
// }

typedef struct {
    double altitude;   /* м */
    int battery;       /* % */
    int satellites;    /* кількість супутників */
} TelemetryPacket;

/* Вправа 2 (★): чи правдоподібний пакет телеметрії:
   altitude від -50 до 1000, battery від 0 до 100, satellites від 0 до 40 (усе включно). */

static inline bool between_int(int v, int left, int right) {
    return v >= left && v <= right;
}
static inline bool between_dbl(double v, double left, double right) {
    return v >= left && v <= right;
}

bool packet_is_valid(const TelemetryPacket *p) {    /* TODO */
    return between_dbl(p->altitude, -50.0, 1000.0) 
    && between_int(p->battery, 0, 100)
    && between_int(p->satellites, 0, 40);
}

typedef enum { MODE_STABILIZE, MODE_LOITER, MODE_RTL, MODE_LAND } FlightMode;

/* Вправа 3 (★): назва режиму: "STABILIZE", "LOITER", "RTL", "LAND"; інше -> "UNKNOWN". */
const char *flight_mode_name(FlightMode mode) {
    switch (mode) {
        case MODE_STABILIZE: return "STABILIZE";
        case MODE_LOITER: return "LOITER";
        case MODE_RTL: return "RTL";
        case MODE_LAND: return "LAND";
    }
    return "UNKNOWN";
}

/* "Об'єкт" статистики польоту: дані в struct, поведінка - у функціях stats_... */
typedef struct {
    int count;       /* скільки вимірів висоти додано */
    double sum;      /* сума висот */
    double max;      /* найбільша висота */
} FlightStats;

/* Вправа 4 (★★): допиши функції FlightStats.
   stats_init - обнулити все.
   stats_add - додати вимір висоти (count, sum, max).
   stats_average - середня висота; якщо вимірів немає — 0.0.
   stats_max - найбільша висота; якщо вимірів немає — 0.0. Обережно: висоти можуть бути
   від'ємні (нижче точки зльоту), тому перший вимір завжди стає максимумом. */
void stats_init(FlightStats *s) {
    s->count = 0;
    s->sum = 0.0;
    s->max = 0.0;
}

void stats_add(FlightStats *s, double altitude) {
    if (s->count == 0 || s->max < altitude) {
        s->max = altitude; 
    }
    s->sum += altitude;
    s->count++;
}

double stats_average(const FlightStats *s) {
    if (s->count == 0) {
        return 0.0;
    }
    return s->sum / s->count;
}

double stats_max(const FlightStats *s) {
    return s->max;
}

#define ROUTE_MAX 4

/* Маршрут: масив точок фіксованого розміру + лічильник заповнених */
typedef struct {
    Point2D points[ROUTE_MAX];
    int count;
} Route;

/* Вправа 5 (★★★): маршрут.
   route_add - додати точку в кінець; якщо місця немає (count == ROUTE_MAX) — false.
   route_length - сумарна довжина маршруту (сума відстаней між сусідніми точками).
   Для 0 або 1 точки — 0.0. Використай point_distance. */
bool route_add(Route *r, Point2D p)
{
    if (r->count >= ROUTE_MAX) {
        return false;
    }
    r->points[r->count++] = p;
    return true;
}

double route_length(const Route *r)
{
    // if (r->count == 0 || r->count == 1) {
    //     return 0.0;
    // }
    double length = 0.0;
    for (int i = 1; i < r->count; i++) {
        length += point_distance(r->points[i-1], r->points[i]);
    }
    return length;
}

int main(void)
{
    Point2D o = {0.0, 0.0};
    Point2D p = {30.0, 40.0};
    check(fabs(point_distance(o, p) - 50.0) < 1e-9, "point_distance((0,0), (30,40)) == 50");
    check(fabs(point_distance(p, p)) < 1e-9, "point_distance(p, p) == 0");

    TelemetryPacket good = {120.5, 87, 12};
    TelemetryPacket edge = {1000.0, 0, 40};
    TelemetryPacket bad_alt = {1000.5, 50, 10};
    TelemetryPacket bad_bat = {10.0, 101, 10};
    TelemetryPacket bad_sat = {10.0, 50, -1};
    check(packet_is_valid(&good), "packet_is_valid(нормальний)");
    check(packet_is_valid(&edge), "packet_is_valid(межі)");
    check(!packet_is_valid(&bad_alt) && !packet_is_valid(&bad_bat) && !packet_is_valid(&bad_sat),
          "!packet_is_valid(поза межами)");

    check(strcmp(flight_mode_name(MODE_RTL), "RTL") == 0, "flight_mode_name(MODE_RTL)");
    check(strcmp(flight_mode_name(MODE_STABILIZE), "STABILIZE") == 0, "flight_mode_name(MODE_STABILIZE)");
    check(strcmp(flight_mode_name((FlightMode)42), "UNKNOWN") == 0, "flight_mode_name(42) == UNKNOWN");

    FlightStats s = {99, 99.0, 99.0};   /* навмисне "сміття": stats_init має все обнулити */
    stats_init(&s);
    check(s.count == 0 && fabs(stats_average(&s)) < 1e-9 && fabs(stats_max(&s)) < 1e-9, "stats порожня: 0, 0.0, 0.0");
    stats_add(&s, 10.0);
    stats_add(&s, 30.0);
    stats_add(&s, 20.0);
    check(s.count == 3, "stats: count == 3");
    check(fabs(stats_average(&s) - 20.0) < 1e-9, "stats_average == 20");
    check(fabs(stats_max(&s) - 30.0) < 1e-9, "stats_max == 30");
    FlightStats below = {7, 1.0, 100.0};
    stats_init(&below);
    stats_add(&below, -5.0);
    stats_add(&below, -2.0);
    check(fabs(stats_max(&below) + 2.0) < 1e-9, "stats_max для від'ємних висот == -2");

    Route r;
    r.count = 0;
    check(fabs(route_length(&r)) < 1e-9, "route_length(порожній) == 0");
    check(route_add(&r, (Point2D){0, 0}), "route_add(0,0)");
    check(fabs(route_length(&r)) < 1e-9, "route_length(1 точка) == 0");
    route_add(&r, (Point2D){30, 40});
    route_add(&r, (Point2D){30, 100});
    check(r.count == 3 && fabs(route_length(&r) - 110.0) < 1e-9, "route_length(3 точки) == 110");
    check(route_add(&r, (Point2D){0, 100}), "route_add(4-та точка) == true");
    check(!route_add(&r, (Point2D){1, 1}) && r.count == ROUTE_MAX, "route_add(5-та точка) == false");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
