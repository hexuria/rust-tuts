/* Lesson section 7: Exposing Rust to C. The C caller of the counter library, built by c/run.sh. */
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>

typedef struct Counter Counter; /* opaque */
typedef struct { int64_t total; size_t name_len; } Stats;
typedef enum { STATUS_OK = 0, STATUS_NULL_ARG = 1, STATUS_BAD_UTF8 = 2 } Status;

Counter *counter_new(const char *name);
Status counter_add(Counter *c, int64_t by);
Status counter_stats(const Counter *c, Stats *out);
Status counter_report(const Counter *c, void (*cb)(void *, int64_t), void *user);
void counter_free(Counter *c);

static void on_total(void *user, int64_t total) {
    *(int64_t *)user = total * 10;
}

int main(void) {
    Counter *c = counter_new("clicks");
    counter_add(c, 3);
    counter_add(c, 4);
    Stats s;
    counter_stats(c, &s);
    int64_t seen = 0;
    counter_report(c, on_total, &seen);
    printf("total=%lld name_len=%zu seen=%lld null=%d\n",
           (long long)s.total, s.name_len, (long long)seen, counter_add(NULL, 1));
    counter_free(c);
    return 0;
}
