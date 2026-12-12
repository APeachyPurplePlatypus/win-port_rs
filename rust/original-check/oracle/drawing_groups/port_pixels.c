/* port_pixels.c -- oracle runners for locking the drawing library's ports, filling and
 * copying areas of them, and cutting pictures out of them.
 *
 * A case describes each port: its height and stride, how its surface lies, whether it has a
 * surface and a bitmap, whether it is locked, and its clip. The surface's pixels are the
 * case's own bitmap. See oracle_support.h.
 */
#include "oracle_support.h"

#define BITMAP_BYTES 768
#define ROW_TABLE_ENTRIES 24
#define FROM_BITMAP 7
#define ONTO_BITMAP 8
#define HANDLE_COUNT 16
#define ARENA_BYTES 4096

struct port_case {
    i16 height;
    i16 stride;
    i16 top_down;
    i16 has_surface;
    i16 has_bitmap;
    i16 locked;
    RECT clip;
};

/* A port made from a case, with its surface record and pixels. */
struct case_port {
    GRPort port;
    GrafRec graf;
    unsigned char *pixels;
    long rows_before[ROW_TABLE_ENTRIES];
};

/* The log the routines report warnings to, whose reporter does nothing. */
__attribute__((weak)) int8_t g_error_log;

static unsigned char arena[ARENA_BYTES];
static unsigned arena_used;
static unsigned blocks_freed;
static unsigned char *pixels_of_bitmap[HANDLE_COUNT];

__attribute__((weak)) void *mem_new(unsigned n)
{
    void *block = arena + arena_used;

    arena_used += (n + 3) & ~3u;
    return block;
}

__attribute__((weak)) void mem_free(void *p)
{
    (void)p;
    blocks_freed++;
}

/* WinG gives a bitmap's pixels by its handle. */
__attribute__((weak)) void *WinGGetDIBPointer(int hbm, void *info)
{
    (void)info;
    return hbm > 0 && hbm < HANDLE_COUNT ? pixels_of_bitmap[hbm] : 0;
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

static void start_case(void)
{
    arena_used = 0;
    blocks_freed = 0;
}

static void make_port(struct case_port *made, const struct port_case *described, int bitmap, unsigned char *pixels)
{
    __builtin_memset(made, 0, sizeof *made);
    made->pixels = pixels;
    pixels_of_bitmap[bitmap] = pixels;
    made->graf.hbm = described->has_bitmap ? bitmap : 0;
    made->graf.topdown = described->top_down;
    made->port.h = described->height;
    made->port.stride = described->stride;
    made->port.rect = described->clip;
    made->port.win = described->has_surface ? &made->graf : 0;
    if (described->locked) {
        made->port.bits = pixels;
        made->port.rows = made->rows_before;
    }
}

/* The table of where rows start, where the port was locked by the routine; noughts
 * otherwise. */
static void write_new_row_table(const struct case_port *made, const struct port_case *described)
{
    long table[ROW_TABLE_ENTRIES];
    int row;

    __builtin_memset(table, 0, sizeof table);
    if (!described->locked && made->port.bits != 0)
        for (row = 0; row < ROW_TABLE_ENTRIES && row < (described->height > 0 ? described->height : 1); row++)
            table[row] = made->port.rows[row];
    write_exactly(table, sizeof table);
}

/* case: a port
 * answer: whether the port is locked (1 byte) */
static void run_grport_is_locked_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    struct port_case described;
    struct case_port made;

    while (read_exactly(&described, sizeof described)) {
        make_port(&made, &described, FROM_BITMAP, pixels);
        write_truth(GRPort_IsLocked(&made.port));
    }
}

/* case: a port
 * answer: its clip */
static void run_grport_get_clip_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    struct port_case described;
    struct case_port made;
    RECT clip;

    while (read_exactly(&described, sizeof described)) {
        make_port(&made, &described, FROM_BITMAP, pixels);
        GRPort_GetClip(&made.port, &clip);
        write_exactly(&clip, sizeof clip);
    }
}

/* case: a port
 * answer: whether it is locked, whether its pixels are its bitmap's (1 byte each), the
 * table of where its rows start (32-bit each) */
static void run_ms_lock_graf_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    struct port_case described;
    struct case_port made;

    while (read_exactly(&described, sizeof described)) {
        start_case();
        make_port(&made, &described, FROM_BITMAP, pixels);
        MSLockGraf(&made.port);
        write_truth(made.port.bits != 0);
        write_truth(made.port.bits == pixels);
        write_new_row_table(&made, &described);
    }
}

/* case: a port
 * answer: whether it is locked, how many blocks were given back (1 byte each) */
static void run_ms_unlock_graf_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    struct port_case described;
    struct case_port made;

    while (read_exactly(&described, sizeof described)) {
        start_case();
        make_port(&made, &described, FROM_BITMAP, pixels);
        MSUnlockGraf(&made.port);
        write_truth(made.port.bits != 0);
        write_exactly(&blocks_freed, 1);
    }
}

/* case: a port, its pixels, the area (when `whole_clip` is nought) and the colour (16-bit)
 * answer: the pixels afterwards, whether the port is locked (1 byte) */
static void run_fill_cases(int whole_clip)
{
    static unsigned char pixels[BITMAP_BYTES];
    struct port_case described;
    struct case_port made;
    RECT area;
    i16 color;

    while (read_exactly(&described, sizeof described) && read_exactly(pixels, sizeof pixels)
           && read_exactly(&area, sizeof area) && read_exactly(&color, sizeof color)) {
        start_case();
        make_port(&made, &described, FROM_BITMAP, pixels);
        if (whole_clip)
            GRPort_FillColor_all(&made.port, color);
        else
            GRPort_FillColor(&made.port, &area, color);
        write_exactly(pixels, sizeof pixels);
        write_truth(made.port.bits != 0);
    }
}

static void run_grport_fill_color_cases(void)
{
    run_fill_cases(0);
}

static void run_grport_fill_color_all_cases(void)
{
    run_fill_cases(1);
}

/* case: the port copied from, the port copied onto, whether they are one port (16-bit), the
 * pixels of each, the source and the destination
 * answer: the pixels copied onto afterwards; whether each port is locked, how many blocks
 * were given back (1 byte each) */
static void run_grport_copy_to_port_cases(void)
{
    static unsigned char from_pixels[BITMAP_BYTES];
    static unsigned char onto_pixels[BITMAP_BYTES];
    struct port_case from_described, onto_described;
    struct case_port from, onto;
    i16 one_port;
    RECT source, destination;
    GRPort *from_port;

    while (read_exactly(&from_described, sizeof from_described)
           && read_exactly(&onto_described, sizeof onto_described) && read_exactly(&one_port, sizeof one_port)
           && read_exactly(from_pixels, sizeof from_pixels) && read_exactly(onto_pixels, sizeof onto_pixels)
           && read_exactly(&source, sizeof source) && read_exactly(&destination, sizeof destination)) {
        start_case();
        make_port(&onto, &onto_described, ONTO_BITMAP, onto_pixels);
        make_port(&from, &from_described, FROM_BITMAP, from_pixels);
        from_port = one_port ? &onto.port : &from.port;
        GRPort_CopyToPort(from_port, &onto.port, &source, &destination);
        write_exactly(onto_pixels, sizeof onto_pixels);
        write_truth(from_port->bits != 0);
        write_truth(onto.port.bits != 0);
        write_exactly(&blocks_freed, 1);
    }
}

/* What a cut takes a picture from, and how: Sprite_ExtractSprite with a key and an area,
 * Sprite_Extract at a place and of a size, keyed on the top left pixel, Sprite_Extract_key_rect
 * with a key colour and an area, and Sprite_Extract_mask with a key colour, a place and a
 * size. A place and a size travel as an area's left and top, and its right and bottom. */
enum cut_routine { EXTRACT_SPRITE, EXTRACT, EXTRACT_KEY_RECT, EXTRACT_MASK };

/* The memory a picture holds before the cut: none, a block it does not hold in place, or one
 * it holds. */
enum earlier_memory { NO_EARLIER_MEMORY, EARLIER_MEMORY_KEPT, EARLIER_MEMORY_HELD };

#define EARLIER_MEMORY_BYTES 16

/* How many bytes each block of memory the system lends was asked for, by its handle less
 * one; resource_system.c keeps it. */
extern unsigned long block_sizes_asked[];
#define PACKED_BYTES_SHOWN 900

struct cut_case {
    i16 routine;
    i16 key;
    RECT area;
    i16 earlier;
};

static void write_rect(const RECT *area)
{
    write_i16(area->left);
    write_i16(area->top);
    write_i16(area->right);
    write_i16(area->bottom);
}

static int cut(Sprite *sprite, GRPort *port, const struct cut_case *described)
{
    const RECT *area = &described->area;

    switch (described->routine) {
    case EXTRACT_SPRITE:
        return Sprite_ExtractSprite(sprite, port, described->key, (RECT *)area);
    case EXTRACT:
        Sprite_Extract(sprite, port, area->left, area->top, area->right, area->bottom);
        return sprite->handle;
    case EXTRACT_KEY_RECT:
        Sprite_Extract_key_rect(sprite, port, (unsigned char)described->key, (RECT *)area);
        return sprite->handle;
    default:
        Sprite_Extract_mask(sprite, port, (unsigned char)described->key, area->left, area->top,
                            area->right, area->bottom);
        return sprite->handle;
    }
}

/* case: a port, which is locked before the cut where it says so; its pixels; the cut
 * answer: whether the cut gave memory, and whether it is the memory the picture held before
 * (16-bit each); the picture's bounds, area, hot spot and key, whether it has a handle and
 * whether its memory is held (16-bit each); whether the port is locked (1 byte); how many bytes the
 * memory given was asked for (16-bit) and its first PACKED_BYTES_SHOWN bytes, or noughts */
static void run_sprite_extract_sprite_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    static const unsigned char no_packed_bytes[PACKED_BYTES_SHOWN];
    struct port_case described;
    struct cut_case cut_described;
    struct case_port made;
    Sprite sprite;
    int earlier_handle, handle;
    int locked_before;

    while (read_exactly(&described, sizeof described) && read_exactly(pixels, sizeof pixels)
           && read_exactly(&cut_described, sizeof cut_described)) {
        start_case();
        locked_before = described.locked;
        described.locked = 0;
        make_port(&made, &described, FROM_BITMAP, pixels);
        if (locked_before)
            MSLockGraf(&made.port);
        __builtin_memset(&sprite, 0, sizeof sprite);
        earlier_handle = 0;
        if (cut_described.earlier != NO_EARLIER_MEMORY) {
            earlier_handle = MSAllocateHandle(EARLIER_MEMORY_BYTES);
            sprite.handle = earlier_handle;
            if (cut_described.earlier == EARLIER_MEMORY_HELD)
                sprite.bits = MSHLock(sprite.handle);
        }
        handle = cut(&sprite, &made.port, &cut_described);
        write_i16(handle != 0);
        write_i16(handle != 0 && handle == earlier_handle);
        write_rect(&sprite.bounds);
        write_rect(&sprite.area);
        write_i16(sprite.hx);
        write_i16(sprite.hy);
        write_i16(sprite.key);
        write_i16(sprite.handle != 0);
        write_i16(sprite.bits != 0);
        write_truth(made.port.bits != 0);
        write_i16(handle != 0 ? (int)block_sizes_asked[handle - 1] : 0);
        if (handle != 0)
            write_exactly(MSHLock(handle), PACKED_BYTES_SHOWN);
        else
            write_exactly(no_packed_bytes, PACKED_BYTES_SHOWN);
        if (handle != 0)
            MSDisposeHandle(handle);
        if (earlier_handle != 0)
            MSDisposeHandle(earlier_handle);
    }
}

/* case: a number (16-bit)
 * answer: the number rounded up to a multiple of four (16-bit) */
static void run_round_up_4_cases(void)
{
    i16 number;

    while (read_exactly(&number, sizeof number))
        write_i16(round_up_4(number));
}

/* The surfaces WinG makes: device contexts and bitmaps numbered from 1 in each case, the
 * bitmaps' pixels from a pool, and the orientation WinG recommends. */
#define SURFACES_PER_CASE 2
#define SURFACE_POOL_BYTES 8192
#define DEVICE_CONTEXT_BITMAP 0x77

static unsigned char surface_pool[SURFACES_PER_CASE][SURFACE_POOL_BYTES];
static unsigned device_contexts_made;
static unsigned bitmaps_made;
static long bitmap_bytes_asked[SURFACES_PER_CASE + 1];
static int bitmap_deleted[SURFACES_PER_CASE + 1];
static int recommended_height;

__attribute__((weak)) unsigned WinGCreateDC(void)
{
    return ++device_contexts_made;
}

__attribute__((weak)) int WinGRecommendDIBFormat(BITMAPINFO *bi)
{
    bi->biHeight = recommended_height;
    return 1;
}

__attribute__((weak)) unsigned WinGCreateBitmap(unsigned hdc, BITMAPINFO *bi, void *bits)
{
    long height = bi->biHeight < 0 ? -bi->biHeight : bi->biHeight;
    long bytes = bi->biWidth * height;

    (void)hdc;
    (void)bits;
    if (bitmaps_made == SURFACES_PER_CASE || bytes > SURFACE_POOL_BYTES)
        return 0;
    bitmaps_made++;
    bitmap_bytes_asked[bitmaps_made] = bytes;
    bitmap_deleted[bitmaps_made] = 0;
    pixels_of_bitmap[bitmaps_made] = surface_pool[bitmaps_made - 1];
    /* WinG left a new surface's pixels unspecified; the port and this stand-in both clear them,
     * so that the gaps a picture leaves at the ends of its rows compare alike. */
    __builtin_memset(pixels_of_bitmap[bitmaps_made], 0, bytes);
    return bitmaps_made;
}

__attribute__((weak)) unsigned SelectObject(unsigned hdc, unsigned object)
{
    (void)hdc;
    (void)object;
    return DEVICE_CONTEXT_BITMAP;
}

__attribute__((weak)) int SetBkMode(unsigned hdc, int mode)
{
    (void)hdc;
    (void)mode;
    return 0;
}

__attribute__((weak)) int DeleteObject(unsigned object)
{
    if (object >= 1 && object <= bitmaps_made)
        bitmap_deleted[object] = 1;
    return 1;
}

__attribute__((weak)) int DeleteDC(unsigned hdc)
{
    (void)hdc;
    return 1;
}

/* A stand-in for the 1995 runtime library's routine that fills memory. */
__attribute__((weak)) void *memset_rtl(void *memory, int value, unsigned count)
{
    return __builtin_memset(memory, value, count);
}

/* How many blocks of the memory the system lends are lent; resource_system.c keeps them. */
extern unsigned blocks_lent(void);

/* How a port is made anew: over an area, or over a width and a height from the origin. */
enum init_routine { INIT_OVER_AREA, INIT_WITH_NO_AREA, INIT_BY_SIZE };

/* What the port has before: no surface, or a surface it made, unlocked or locked. */
enum earlier_surface { NO_EARLIER_SURFACE, EARLIER_SURFACE_UNLOCKED, EARLIER_SURFACE_LOCKED };

struct init_case {
    i16 recommended_height;
    i16 orientation;
    i16 warned_before;
    i16 earlier;
    RECT earlier_area;
    i16 routine;
    RECT area;
};

static int init_port(GRPort *port, const struct init_case *described)
{
    switch (described->routine) {
    case INIT_OVER_AREA:
        return GRPort_Init(port, (RECT *)&described->area);
    case INIT_WITH_NO_AREA:
        return GRPort_Init(port, 0);
    default:
        return GRPort_Init_wh(port, described->area.right, described->area.bottom);
    }
}

/* case: how WinG recommends surfaces lie and the orientation the game asks for, whether the
 * warning was given before, the surface the port has before and the area it was made over,
 * and how the port is made anew
 * answer: what the routine gives (16-bit); the port's width, height, stride, colour seed,
 * bounds and clip (16-bit each); whether it is locked and has a surface (1 byte each); the
 * table of where its rows start (32-bit each, noughts where it is not locked); its surface
 * record's device context, palette, bitmap, previous object, orientation, width, height and
 * stride (16-bit each, noughts without a surface); the bytes of its bitmap (32-bit); whether
 * the earlier surface's bitmap was let go (1 byte); the warning given, the library's error and
 * the blocks lent for surface records (16-bit each); the blocks lent once the port is let go,
 * which the port's own memory counts with its bitmaps and tables of rows (16-bit) */
static void run_grport_init_cases(void)
{
    struct init_case described;
    GRPort port;
    GrafRec *graf;
    unsigned earlier_bitmap;
    long table[ROW_TABLE_ENTRIES];
    int32_t bitmap_bytes;
    int row, made;

    while (read_exactly(&described, sizeof described)) {
        start_case();
        device_contexts_made = 0;
        bitmaps_made = 0;
        recommended_height = described.recommended_height;
        g_wing_warned = described.warned_before;
        set_wing_orientation(described.orientation);
        __builtin_memset(&port, 0, sizeof port);
        earlier_bitmap = 0;
        if (described.earlier != NO_EARLIER_SURFACE) {
            GRPort_Init(&port, &described.earlier_area);
            earlier_bitmap = port.win != 0 ? ((GrafRec *)port.win)->hbm : 0;
            if (described.earlier == EARLIER_SURFACE_UNLOCKED)
                MSUnlockGraf(&port);
        }
        g_gr_error = -1;
        made = init_port(&port, &described);
        graf = (GrafRec *)port.win;
        write_i16(made);
        write_i16(port.w);
        write_i16(port.h);
        write_i16(port.stride);
        write_i16(port.current);
        write_rect(&port.bounds);
        write_rect(&port.rect);
        write_truth(port.bits != 0);
        write_truth(graf != 0);
        __builtin_memset(table, 0, sizeof table);
        if (port.bits != 0)
            for (row = 0; row < ROW_TABLE_ENTRIES && row < port.h; row++)
                table[row] = port.rows[row];
        write_exactly(table, sizeof table);
        write_i16(graf != 0 ? graf->hdc : 0);
        write_i16(graf != 0 ? graf->hobj : 0);
        write_i16(graf != 0 ? graf->hbm : 0);
        write_i16(graf != 0 ? graf->old : 0);
        write_i16(graf != 0 ? graf->topdown : 0);
        write_i16(graf != 0 ? graf->w : 0);
        write_i16(graf != 0 ? graf->h : 0);
        write_i16(graf != 0 ? graf->stride : 0);
        bitmap_bytes = graf != 0 ? bitmap_bytes_asked[graf->hbm] : 0;
        write_exactly(&bitmap_bytes, sizeof bitmap_bytes);
        write_truth(earlier_bitmap != 0 && bitmap_deleted[earlier_bitmap]);
        write_i16(g_wing_warned);
        write_i16(g_gr_error);
        write_i16(blocks_lent());
        GRPort_Init(&port, 0);
        write_i16(blocks_lent());
    }
}

/* case: a word (16-bit)
 * answer: the word with its bytes swapped (16-bit) */
static void run_byte_swap_cases(void)
{
    u16 word;

    while (read_exactly(&word, sizeof word))
        write_i16(byte_swap_1068_97f1(word));
}

/* case: a surface's stride and height (16-bit each) and its pixels
 * answer: the pixels afterwards; the blocks lent for scratch afterwards (16-bit) */
static void run_wing_dib_flip_cases(void)
{
    static unsigned char pixels[BITMAP_BYTES];
    GrafRec graf;
    i16 stride, height;

    while (read_exactly(&stride, sizeof stride) && read_exactly(&height, sizeof height)
           && read_exactly(pixels, sizeof pixels)) {
        __builtin_memset(&graf, 0, sizeof graf);
        pixels_of_bitmap[FROM_BITMAP] = pixels;
        graf.hbm = FROM_BITMAP;
        graf.stride = stride;
        graf.h = height;
        wing_dib_flip((Wing *)&graf);
        write_exactly(pixels, sizeof pixels);
        write_i16(blocks_lent());
    }
}

/* A drawing port's own way to resize, which only the C++ compiler builds, under the name it
 * gives it; a case can have the port refuse instead. */
extern int resize_port_alone(void *port, RECT *area) __asm__("_ZN6GRPort14ResizePort_ownEP4RECT");
static int resize_refuses;

/* The one routine the original looks up in a drawing port. */
int resize_port_by_class(GRPort *port, RECT *area) __asm__("_ZN6GRPort10ResizePortEP4RECT");
__attribute__((weak)) int resize_port_by_class(GRPort *port, RECT *area)
{
    return resize_refuses ? 0 : resize_port_alone(port, area);
}

/* The program's case picture, and how many resources were released; resource_system.c
 * keeps them. */
extern void use_case_picture(const unsigned char *bytes, unsigned length);
extern unsigned resources_freed_so_far(void);

#define CASE_PICTURE 5000
#define LOADED_PICTURE_BYTES 0x1000
#define CTABLE_BYTES 0x41e
#define SHOWN_PIXELS 0x800

struct load_case {
    i16 recommended_height;
    i16 orientation;
    i16 picture;
    i16 resize_refuses;
    i16 first;
    i16 count;
    i16 port_seed;
    i16 picture_length;
    u32 generator;
};

/* case: how WinG recommends surfaces lie and the orientation the game asks for, the picture
 * asked for, whether the port refuses to resize, the first colour and how many, the seed the
 * port took colours with last, the length of the program's case picture (16-bit each), the
 * random generator (32-bit), the case picture, the colour table
 * answer: what the routine gives, the library's error (16-bit each); the port's width,
 * height, stride and seed (16-bit each); whether it is locked and has a surface (1 byte
 * each); its first SHOWN_PIXELS bytes of pixels, or noughts; the colour table afterwards;
 * the random generator (32-bit); the resources found and not released (16-bit) */
static void run_grport_load_picture_cases(void)
{
    static unsigned char picture[LOADED_PICTURE_BYTES];
    static unsigned char table[CTABLE_BYTES];
    unsigned char shown[SHOWN_PIXELS];
    struct load_case described;
    GRPort port;
    unsigned released_before;
    long pixel_bytes;

    while (read_exactly(&described, sizeof described) && read_exactly(picture, sizeof picture)
           && read_exactly(table, sizeof table)) {
        start_case();
        device_contexts_made = 0;
        bitmaps_made = 0;
        recommended_height = described.recommended_height;
        set_wing_orientation(described.orientation);
        resize_refuses = described.resize_refuses;
        use_case_picture(picture, (unsigned)described.picture_length);
        __builtin_memcpy(&g_picture_resource_type, "CvPc", sizeof g_picture_resource_type);
        generator_state = described.generator;
        g_gr_error = -1;
        __builtin_memset(&port, 0, sizeof port);
        port.current = described.port_seed;
        released_before = resources_freed_so_far();
        write_i16(GRPort_LoadPicture(&port, described.picture, described.first, described.count,
                                     (struct logpal *)table));
        write_i16(g_gr_error);
        write_i16(port.w);
        write_i16(port.h);
        write_i16(port.stride);
        write_i16(port.current);
        write_truth(port.bits != 0);
        write_truth(port.win != 0);
        __builtin_memset(shown, 0, sizeof shown);
        pixel_bytes = (long)port.stride * port.h;
        if (port.bits != 0)
            __builtin_memcpy(shown, port.bits, pixel_bytes < SHOWN_PIXELS ? pixel_bytes : SHOWN_PIXELS);
        write_exactly(shown, sizeof shown);
        write_exactly(table, sizeof table);
        write_generator_state();
        write_i16((described.picture == CASE_PICTURE) - (int)(resources_freed_so_far() - released_before));
        GRPort_Init(&port, 0);
    }
}

const struct oracle_runner port_pixels_runners[] = {
    { "GRPort_IsLocked", run_grport_is_locked_cases },
    { "GRPort_GetClip", run_grport_get_clip_cases },
    { "MSLockGraf", run_ms_lock_graf_cases },
    { "MSUnlockGraf", run_ms_unlock_graf_cases },
    { "GRPort_FillColor", run_grport_fill_color_cases },
    { "GRPort_FillColor_all", run_grport_fill_color_all_cases },
    { "GRPort_CopyToPort", run_grport_copy_to_port_cases },
    { "Sprite_ExtractSprite", run_sprite_extract_sprite_cases },
    { "round_up_4", run_round_up_4_cases },
    { "GRPort_Init", run_grport_init_cases },
    { "byte_swap_1068_97f1", run_byte_swap_cases },
    { "wing_dib_flip", run_wing_dib_flip_cases },
    { "GRPort_LoadPicture", run_grport_load_picture_cases },
};
const unsigned port_pixels_runner_count = sizeof port_pixels_runners / sizeof port_pixels_runners[0];
