/* sprite_pictures.c -- oracle runners for the scale pictures are drawn at, and for drawing
 * pictures on ports.
 *
 * Each case starts from a library that has kept no scale. The clock reads the case's tick
 * count for each step, through the shared stand-in's ticks_to_report. See oracle_support.h.
 */
#include "oracle_support.h"

#define SCALE_STEPS 20
#define SPRITE_BYTES 512
#define BITMAP_BYTES 768
#define KEPT_SCALES 16
#define SCALE_MAP_ENTRIES 0x400

__attribute__((weak)) void SetRect(RECT *area, int left, int top, int right, int bottom)
{
    area->left = left;
    area->top = top;
    area->right = right;
    area->bottom = bottom;
}

__attribute__((weak)) void OffsetRect(RECT *area, int across, int down)
{
    area->left += across;
    area->right += across;
    area->top += down;
    area->bottom += down;
}

static void forget_every_scale(void)
{
    __builtin_memset(g_scale_cache, 0, sizeof(ScaleSlot) * KEPT_SCALES);
    g_scale_map = 0;
    g_scale_num = 0;
    g_scale_den = 0;
    ticks_to_report = 0;
}

static int current_slot(void)
{
    int slot;

    for (slot = 0; slot < KEPT_SCALES; slot++)
        if (g_scale_map == g_scale_cache[slot].map)
            return slot;
    return -1;
}

/* case: the clock's tick count at each step (32-bit); then, for each step, a numerator and a
 * denominator, or for a step whose numerator is -100, a reset (16-bit)
 * answer: after each step, the scale, the slot drawn with (16-bit each), each slot's
 * numerator, denominator (16-bit) and stamp (32-bit), and the map drawn with */
static void run_scale_steps_cases(void)
{
    i32 ticks[SCALE_STEPS];
    i16 steps[SCALE_STEPS][2];
    int step, slot;

    while (read_exactly(ticks, sizeof ticks) && read_exactly(steps, sizeof steps)) {
        forget_every_scale();
        for (step = 0; step < SCALE_STEPS; step++) {
            ticks_to_report = ticks[step];
            if (steps[step][0] == -100)
                scale_cache_reset();
            else
                SetGlobalSpriteScale(steps[step][0], steps[step][1]);
            write_i16(g_scale_num);
            write_i16(g_scale_den);
            write_i16(current_slot());
            for (slot = 0; slot < KEPT_SCALES; slot++) {
                i32 stamp = g_scale_cache[slot].stamp;

                write_i16(g_scale_cache[slot].num);
                write_i16(g_scale_cache[slot].den);
                write_exactly(&stamp, sizeof stamp);
            }
            write_exactly(g_scale_map, SCALE_MAP_ENTRIES * sizeof(i16));
        }
    }
}

/* case: a numerator and a denominator to set, an amount, a start and whether to be exact
 * (16-bit each)
 * answer: the scale the library reads back, and ScaleMult's result (16-bit each) */
static void run_scale_mult_cases(void)
{
    i16 a[5];
    int numerator, denominator;

    while (read_exactly(a, sizeof a)) {
        forget_every_scale();
        SetGlobalSpriteScale(a[0], a[1]);
        GetGlobalSpriteScale(&numerator, &denominator);
        write_i16(numerator);
        write_i16(denominator);
        write_i16(ScaleMult(a[2], a[3], a[4]));
    }
}

struct sprite_case {
    i16 numerator, denominator;
    RECT bounds, area;
    i16 hot_x, hot_y, key;
    i16 port_height, port_stride, top_down;
    RECT clip;
    i16 colour, x, y, ink;
};

/* case: a sprite case, the picture's rows, the port's pixels
 * answer: the area drawn on, then the port's pixels */
static void run_sprite_cases(int routine)
{
    static unsigned char rows[SPRITE_BYTES];
    static unsigned char pixels[BITMAP_BYTES];
    struct sprite_case c;
    Sprite sprite;
    GRPort port;
    GrafRec graf;
    RECT drawn;

    while (read_exactly(&c, sizeof c) && read_exactly(rows, sizeof rows) && read_exactly(pixels, sizeof pixels)) {
        forget_every_scale();
        SetGlobalSpriteScale(c.numerator, c.denominator);
        __builtin_memset(&sprite, 0, sizeof sprite);
        sprite.bounds = c.bounds;
        sprite.area = c.area;
        sprite.hx = c.hot_x;
        sprite.hy = c.hot_y;
        sprite.key = (unsigned char)c.key;
        sprite.bits = rows;
        __builtin_memset(&graf, 0, sizeof graf);
        graf.topdown = c.top_down;
        __builtin_memset(&port, 0, sizeof port);
        port.h = c.port_height;
        port.stride = c.port_stride;
        port.rect = c.clip;
        port.bits = pixels;
        port.win = &graf;
        switch (routine) {
        case 0: Sprite_DrawSprite(&drawn, &sprite, &port, c.colour, c.x, c.y); break;
        case 1: Sprite_DrawMonoSprite(&drawn, &sprite, &port, c.colour, c.x, c.y, (unsigned char)c.ink); break;
        case 2: Sprite_Draw(&drawn, &sprite, &port, c.x, c.y); break;
        case 3: Sprite_DrawMono(&drawn, &sprite, &port, c.x, c.y, (unsigned char)c.ink); break;
        case 4: sprite_draw_in_colour(&drawn, &sprite, &port, (unsigned char)c.colour, c.x, c.y); break;
        case 5: sprite_draw9_in_colour(&drawn, &sprite, &port, (unsigned char)c.colour, c.x, c.y, (unsigned char)c.ink); break;
        default: sprite_draw_colour_fe(&drawn, &sprite, &port, c.x, c.y); break;
        }
        write_exactly(&drawn, sizeof drawn);
        write_exactly(pixels, sizeof pixels);
    }
}

static void run_sprite_draw_sprite_cases(void) { run_sprite_cases(0); }
static void run_sprite_draw_mono_sprite_cases(void) { run_sprite_cases(1); }
static void run_sprite_draw_cases(void) { run_sprite_cases(2); }
static void run_sprite_draw_mono_cases(void) { run_sprite_cases(3); }
static void run_sprite_draw_in_colour_cases(void) { run_sprite_cases(4); }
static void run_sprite_draw9_in_colour_cases(void) { run_sprite_cases(5); }
static void run_sprite_draw_colour_fe_cases(void) { run_sprite_cases(6); }

const struct oracle_runner sprite_pictures_runners[] = {
    { "SetGlobalSpriteScale", run_scale_steps_cases },
    { "ScaleMult", run_scale_mult_cases },
    { "Sprite_DrawSprite", run_sprite_draw_sprite_cases },
    { "Sprite_DrawMonoSprite", run_sprite_draw_mono_sprite_cases },
    { "sprite_draw", run_sprite_draw_cases },
    { "Sprite_DrawMono", run_sprite_draw_mono_cases },
    { "sprite_draw_in_colour", run_sprite_draw_in_colour_cases },
    { "sprite_draw9_in_colour", run_sprite_draw9_in_colour_cases },
    { "sprite_draw_colour_fe", run_sprite_draw_colour_fe_cases },
};
const unsigned sprite_pictures_runner_count = sizeof sprite_pictures_runners / sizeof sprite_pictures_runners[0];
