/* color_tables.c -- oracle runners for the drawing library's colour tables: setting their
 * colours, having the system's palette and a surface's bitmap take them.
 *
 * A case carries a table's record whole and each answer gives it back, with what the system's
 * palette and the bitmap were given. The system's calls are stand-ins that keep what they are
 * given. See oracle_support.h.
 */
#include "oracle_support.h"

#define CTABLE_BYTES 0x41e
#define COLOUR_COUNT 0x100
#define PICTURE_COLOUR_BYTES (3 * COLOUR_COUNT)

typedef struct { unsigned char blue, green, red, reserved; } bitmap_colour;

/* The one system palette a case sets colours of, and the colours it holds. */
static int palette_calls;
static unsigned palette_set;
static PALETTEENTRY palette_colours[COLOUR_COUNT];

/* The one bitmap a case sets colours of, and the colours it holds. */
static int bitmap_calls;
static unsigned bitmap_device_context;
static bitmap_colour bitmap_colours[COLOUR_COUNT];

__attribute__((weak)) void SetPaletteEntries(unsigned palette, unsigned start, unsigned count, void *entries)
{
    palette_calls++;
    palette_set = palette;
    __builtin_memcpy(&palette_colours[start], entries, count * sizeof(PALETTEENTRY));
}

__attribute__((weak)) int WinGSetDIBColorTable(unsigned hdc, unsigned start, unsigned count, void *colours)
{
    bitmap_calls++;
    bitmap_device_context = hdc;
    __builtin_memcpy(&bitmap_colours[start], colours, count * sizeof(bitmap_colour));
    return (int)count;
}

static unsigned char table[CTABLE_BYTES];

static void start_case(void)
{
    palette_calls = 0;
    palette_set = 0;
    __builtin_memset(palette_colours, 0, sizeof palette_colours);
    bitmap_calls = 0;
    bitmap_device_context = 0;
    __builtin_memset(bitmap_colours, 0, sizeof bitmap_colours);
}

/* The colours the system's palette `palette` holds: nought where it was given none. */
static void write_palette_colours(unsigned palette)
{
    static const PALETTEENTRY none[COLOUR_COUNT];

    if (palette_calls != 0 && palette_set == palette)
        write_exactly(palette_colours, sizeof palette_colours);
    else
        write_exactly(none, sizeof none);
}

/* The colours the bitmap of `device_context` holds: nought where it was given none. */
static void write_bitmap_colours(unsigned device_context)
{
    static const bitmap_colour none[COLOUR_COUNT];

    if (bitmap_calls != 0 && bitmap_device_context == device_context)
        write_exactly(bitmap_colours, sizeof bitmap_colours);
    else
        write_exactly(none, sizeof none);
}

struct entry_case {
    i16 reserved_count;
    i16 index;
    i16 red;
    i16 green;
    i16 blue;
};

/* case: how many colours the system keeps at each end, the colour's index and its red, green
 * and blue (16-bit each), the table
 * answer: the table afterwards */
static void run_ms_set_ct_entry_cases(void)
{
    struct entry_case described;

    while (read_exactly(&described, sizeof described) && read_exactly(table, sizeof table)) {
        g_reserved_count = described.reserved_count;
        MSSetCTEntry((struct logpal *)table, described.index, (unsigned char)described.red,
                     (unsigned char)described.green, (unsigned char)described.blue);
        write_exactly(table, sizeof table);
    }
}

struct fill_case {
    i16 palette_mode;
    i16 reserved_count;
    u32 generator;
    i16 start;
    i16 count;
};

/* case: the palette mode, the colours the system keeps (16-bit each), the random generator
 * (32-bit), where to start and how many colours (16-bit each), the table, the picture's
 * colours (when `with_colours`)
 * answer: the table afterwards, the random generator (32-bit), the colours of the table's
 * system palette */
static void run_fill_cases(int with_colours)
{
    static unsigned char colours[PICTURE_COLOUR_BYTES];
    struct fill_case described;

    while (read_exactly(&described, sizeof described) && read_exactly(table, sizeof table)
           && (!with_colours || read_exactly(colours, sizeof colours))) {
        start_case();
        g_palette_mode = described.palette_mode;
        g_reserved_count = described.reserved_count;
        generator_state = described.generator;
        if (with_colours)
            CTable_Fill((CTable *)table, described.start, described.count, colours);
        else
            CTable_UpdatePal((CTable *)table, described.start, described.count);
        write_exactly(table, sizeof table);
        write_generator_state();
        write_palette_colours(((CTable *)table)->hpal);
    }
}

static void run_ctable_fill_cases(void)
{
    run_fill_cases(1);
}

static void run_ctable_update_pal_cases(void)
{
    run_fill_cases(0);
}

struct sync_case {
    i16 device_context;
    i16 port_seed;
    i16 count;
};

/* case: the surface's device context, the seed the port took colours with last, how many
 * colours to send (16-bit each; GRPort_ColorSync sends all), the table
 * answer: the port's seed afterwards (16-bit), the colours of the surface's bitmap */
static void run_sync_cases(int whole_table)
{
    struct sync_case described;
    GrafRec graf;
    GRPort port;

    while (read_exactly(&described, sizeof described) && read_exactly(table, sizeof table)) {
        start_case();
        __builtin_memset(&graf, 0, sizeof graf);
        __builtin_memset(&port, 0, sizeof port);
        graf.hdc = (unsigned)described.device_context;
        port.win = &graf;
        port.current = described.port_seed;
        if (whole_table)
            GRPort_ColorSync(&port, (CTable *)table);
        else
            wing_set_dib_colours(&graf, table, 0, described.count);
        write_i16(port.current);
        write_bitmap_colours(graf.hdc);
    }
}

static void run_grport_color_sync_cases(void)
{
    run_sync_cases(1);
}

static void run_wing_set_dib_colours_cases(void)
{
    run_sync_cases(0);
}

const struct oracle_runner color_tables_runners[] = {
    { "MSSetCTEntry", run_ms_set_ct_entry_cases },
    { "CTable_Fill", run_ctable_fill_cases },
    { "CTable_UpdatePal", run_ctable_update_pal_cases },
    { "GRPort_ColorSync", run_grport_color_sync_cases },
    { "wing_set_dib_colours", run_wing_set_dib_colours_cases },
};
const unsigned color_tables_runner_count = sizeof color_tables_runners / sizeof color_tables_runners[0];
