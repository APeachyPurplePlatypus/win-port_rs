/* library_fields.c -- oracle runners for the drawing library's one-line routines, and for
 * setting and resetting a port's clip. See oracle_support.h.
 */
#include "oracle_support.h"

__attribute__((weak)) int8_t g_error_log;

__attribute__((weak)) void SetRect(RECT *area, int left, int top, int right, int bottom)
{
    area->left = left;
    area->top = top;
    area->right = right;
    area->bottom = bottom;
}

__attribute__((weak)) int IntersectRect(RECT *d, RECT *a, RECT *b)
{
    RECT r;

    r.left = a->left > b->left ? a->left : b->left;
    r.top = a->top > b->top ? a->top : b->top;
    r.right = a->right < b->right ? a->right : b->right;
    r.bottom = a->bottom < b->bottom ? a->bottom : b->bottom;
    if (r.left >= r.right || r.top >= r.bottom) {
        d->left = d->top = d->right = d->bottom = 0;
        return 0;
    }
    *d = r;
    return 1;
}

static void write_rect(const RECT *area)
{
    write_i16(area->left);
    write_i16(area->top);
    write_i16(area->right);
    write_i16(area->bottom);
}

/* case: an area; answer: its width or height */
static void run_rect_cases(int (*measure)(RECT *))
{
    RECT area;

    while (read_exactly(&area, sizeof area))
        write_i16(measure(&area));
}

static void run_rect_width_1068_96a9_cases(void) { run_rect_cases(rect_width_1068_96a9); }
static void run_rect_height_1068_96c8_cases(void) { run_rect_cases(rect_height_1068_96c8); }

/* case: a picture's bounds and area; answer: the width or height of its bounds */
static void run_sprite_rect_cases(int (*measure)(void *))
{
    Sprite sprite;

    __builtin_memset(&sprite, 0, sizeof sprite);
    while (read_exactly(&sprite.bounds, sizeof sprite.bounds) && read_exactly(&sprite.area, sizeof sprite.area))
        write_i16(measure(&sprite));
}

static void run_rect_width_1068_99a9_cases(void) { run_sprite_rect_cases(rect_width_1068_99a9); }
static void run_rect_height_1068_99c8_cases(void) { run_sprite_rect_cases(rect_height_1068_99c8); }

/* case: a port's height, stride and bounds; answer: what the routine reads */
static void run_port_cases(int routine)
{
    static unsigned char pixels[4];
    i16 a[2];
    GRPort port;
    GrafRec graf;

    __builtin_memset(&port, 0, sizeof port);
    while (read_exactly(a, sizeof a) && read_exactly(&port.bounds, sizeof port.bounds)) {
        port.h = a[0];
        port.stride = a[1];
        port.bits = pixels;
        port.win = &graf;
        switch (routine) {
        case 0: write_i16(port_stride_1068_986d(&port)); break;
        case 1: write_i16(port_height_1068_9886(&port)); break;
        case 2: write_i16(port_surface_1068_989f(&port) == pixels); break;
        case 3: write_i16(port_bounds(&port) == &port.bounds); write_rect(port_bounds(&port)); break;
        case 4: write_i16(GRPort_GetWin_1068_968c(&port) == &graf); break;
        default: write_i16(GRPort_GetWin_1068_d91d(&port) == &graf); break;
        }
    }
}

static void run_port_stride_1068_986d_cases(void) { run_port_cases(0); }
static void run_port_height_1068_9886_cases(void) { run_port_cases(1); }
static void run_port_surface_1068_989f_cases(void) { run_port_cases(2); }
static void run_port_bounds_cases(void) { run_port_cases(3); }
static void run_GRPort_GetWin_1068_968c_cases(void) { run_port_cases(4); }
static void run_GRPort_GetWin_1068_d91d_cases(void) { run_port_cases(5); }

/* case: a window object's style; answer: whether the routine gives its window, or its
 * colours */
static void run_screen_cases(int gives_colours)
{
    static char window[4], colours[4];
    Screen screen;

    __builtin_memset(&screen, 0, sizeof screen);
    while (read_exactly(&screen.style, sizeof screen.style)) {
        screen.win = window;
        screen.ctable = colours;
        if (gives_colours)
            write_i16(get_ctable_1068_d77f(&screen) == colours);
        else
            write_i16(get_win_1068_d72a(&screen) == window);
    }
}

static void run_get_win_1068_d72a_cases(void) { run_screen_cases(0); }
static void run_get_ctable_1068_d77f_cases(void) { run_screen_cases(1); }

/* case: a hot spot to set, then one to read back; answer: the hot spot after each */
static void run_hot_spot_cases(void)
{
    i16 a[4];
    int x, y;
    Sprite sprite;

    __builtin_memset(&sprite, 0, sizeof sprite);
    while (read_exactly(a, sizeof a)) {
        Sprite_SetHotSpot(&sprite, a[0], a[1]);
        write_i16(sprite.hx);
        write_i16(sprite.hy);
        sprite.hx = a[2];
        sprite.hy = a[3];
        Sprite_GetHotSpot(&sprite, &x, &y);
        write_i16(x);
        write_i16(y);
    }
}

/* case: the colour kept, and the colour to set; answer: the colour given back, then the
 * colour kept */
static void run_text_color_cases(void)
{
    i16 a[2];

    while (read_exactly(a, sizeof a)) {
        g_line_color_index = (unsigned char)a[0];
        write_i16(TextColor((unsigned char)a[1]));
        write_i16(g_line_color_index);
    }
}

/* case: a number; answer: the error number kept */
static void run_error_code_set_cases(void)
{
    i16 code;

    while (read_exactly(&code, sizeof code)) {
        g_gr_error = -1;
        error_code_set(code);
        write_i16(g_gr_error);
    }
}

/* case: two numbers; answer: the routine's pick */
static void run_pick_cases(int (*pick)(int, int))
{
    i16 a[2];

    while (read_exactly(a, sizeof a))
        write_i16(pick(a[0], a[1]));
}

static void run_min_int_1068_9847_cases(void) { run_pick_cases(min_int_1068_9847); }
static void run_max_int_1068_98e4_cases(void) { run_pick_cases(max_int_1068_98e4); }

/* case: the clock's tick count (32-bit); answer: what the routine reads (32-bit) */
static void run_ms_get_ticks_cases(void)
{
    i32 ticks;

    while (read_exactly(&ticks, sizeof ticks)) {
        i32 read;

        ticks_to_report = ticks;
        read = MSGetTicks_1068_990a();
        write_exactly(&read, sizeof read);
    }
}

/* case: a number; answer: the number given back */
static void run_swap_word_identity_cases(void)
{
    i16 word;

    while (read_exactly(&word, sizeof word))
        write_i16(swap_word_identity_1068_9518(word));
}

/* case: the error log's byte; answer: the byte after an error is reported */
static void run_report_error_cases(void)
{
    i16 log;

    while (read_exactly(&log, sizeof log)) {
        g_error_log = (int8_t)log;
        report_error_1068_963d(&g_error_log, "Error");
        write_i16(g_error_log);
    }
}

/* case: a port's bounds, its clip, and an area; answer: the clip after the routine */
static void run_clip_cases(int routine)
{
    RECT a[3];
    GRPort port;
    GrafRec graf;

    __builtin_memset(&port, 0, sizeof port);
    while (read_exactly(a, sizeof a)) {
        port.bounds = a[0];
        port.rect = a[1];
        port.win = &graf;
        switch (routine) {
        case 0: GRPort_SetClip(&port, &a[2]); break;
        case 1: GRPort_ResetClip(&port); break;
        default: MSSetClip(&graf, &a[2]); break;
        }
        write_rect(&port.rect);
        write_rect(&port.bounds);
    }
}

static void run_GRPort_SetClip_cases(void) { run_clip_cases(0); }
static void run_GRPort_ResetClip_cases(void) { run_clip_cases(1); }
static void run_MSSetClip_cases(void) { run_clip_cases(2); }

const struct oracle_runner library_fields_runners[] = {
    { "rect_width_1068_96a9", run_rect_width_1068_96a9_cases },
    { "rect_height_1068_96c8", run_rect_height_1068_96c8_cases },
    { "rect_width_1068_99a9", run_rect_width_1068_99a9_cases },
    { "rect_height_1068_99c8", run_rect_height_1068_99c8_cases },
    { "port_stride_1068_986d", run_port_stride_1068_986d_cases },
    { "port_height_1068_9886", run_port_height_1068_9886_cases },
    { "port_surface_1068_989f", run_port_surface_1068_989f_cases },
    { "port_bounds", run_port_bounds_cases },
    { "GRPort_GetWin_1068_968c", run_GRPort_GetWin_1068_968c_cases },
    { "GRPort_GetWin_1068_d91d", run_GRPort_GetWin_1068_d91d_cases },
    { "get_win_1068_d72a", run_get_win_1068_d72a_cases },
    { "get_ctable_1068_d77f", run_get_ctable_1068_d77f_cases },
    { "Sprite_SetHotSpot", run_hot_spot_cases },
    { "TextColor", run_text_color_cases },
    { "error_code_set", run_error_code_set_cases },
    { "min_int_1068_9847", run_min_int_1068_9847_cases },
    { "max_int_1068_98e4", run_max_int_1068_98e4_cases },
    { "MSGetTicks_1068_990a", run_ms_get_ticks_cases },
    { "swap_word_identity_1068_9518", run_swap_word_identity_cases },
    { "report_error_1068_963d", run_report_error_cases },
    { "GRPort_SetClip", run_GRPort_SetClip_cases },
    { "GRPort_ResetClip", run_GRPort_ResetClip_cases },
    { "MSSetClip", run_MSSetClip_cases },
};
const unsigned library_fields_runner_count = sizeof library_fields_runners / sizeof library_fields_runners[0];
