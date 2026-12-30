#ifndef GEO_H
#define GEO_H

typedef struct {
    double x;
    double y;
} Point2D;

double point_distance(Point2D p, Point2D other);

#endif /* GEO_H */