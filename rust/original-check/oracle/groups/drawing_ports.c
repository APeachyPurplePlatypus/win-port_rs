/* drawing_ports.c -- oracle runners for the routines that make a drawing port.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

extern void make_port(GRPort *port) __asm__("_ZN6GRPortC1Ev");

/* The call on Windows these routines make, as Windows does it. */
__attribute__((weak)) void SetRect(RECT *area, int left, int top, int right, int bottom)
{
    area->left = left;
    area->top = top;
    area->right = right;
    area->bottom = bottom;
}

/* case:   the byte every byte of the port holds before, whether an area is given (one
 *         byte each), the area's left, top, right and bottom (16-bit each)
 * answer: the port's bytes afterwards */
static void run_GRPort_InitStruct_cases(void)
{
    struct {
        unsigned char before;
        unsigned char area_given;
        RECT area;
    } __attribute__((packed)) given;
    GRPort port;
    RECT area;

    while (read_exactly(&given, sizeof given)) {
        __builtin_memset(&port, given.before, sizeof port);
        area = given.area;
        GRPort_InitStruct(&port, given.area_given ? &area : 0);
        write_exactly(&port, sizeof port);
    }
}

/* case:   the byte every byte of the port holds before
 * answer: the port's bytes afterwards, apart from the pointer to its class's routines,
 *         which the C port sets to a tag of its own */
static void run_GRPort_ctor_cases(void)
{
    unsigned char before;
    GRPort port;

    while (read_exactly(&before, 1)) {
        __builtin_memset(&port, before, sizeof port);
        make_port(&port);
        write_exactly((char *)&port + sizeof port.vptr, sizeof port - sizeof port.vptr);
    }
}

const struct oracle_runner drawing_ports_runners[] = {
    { "GRPort_InitStruct", run_GRPort_InitStruct_cases },
    { "GRPort_ctor", run_GRPort_ctor_cases },
};
const unsigned drawing_ports_runner_count =
    sizeof drawing_ports_runners / sizeof drawing_ports_runners[0];
