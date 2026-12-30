#include <math.h>
#include "geo.h"

static inline double square (double a) {
    return a * a;
}

double point_distance(Point2D p, Point2D other) {
    return sqrt(square(p.x - other.x) + square(p.y - other.y));
}