/* Lesson section 6: Linking your own C code. Built by c/run.sh. */
#include <stddef.h>
#include <stdint.h>

typedef struct { double x; double y; } Point;

double point_dist2(Point a, Point b) {
    double dx = a.x - b.x, dy = a.y - b.y;
    return dx * dx + dy * dy;
}

typedef int32_t (*visit_fn)(int32_t value, void *user);

/* Calls f on each element until it returns nonzero. Returns how many calls returned 0. */
size_t for_each_i32(const int32_t *data, size_t len, visit_fn f, void *user) {
    size_t ok = 0;
    for (size_t i = 0; i < len; i++) {
        if (f(data[i], user) != 0) break;
        ok++;
    }
    return ok;
}
