/* native_trade.c -- oracle runners for what a native village asks and pays for goods.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define TRADE_MAP_WIDTH 12
#define TRADE_MAP_HEIGHT 12
#define TRADE_MAP_BYTES (TRADE_MAP_WIDTH * TRADE_MAP_HEIGHT)
#define FIELD_STEPS 21
#define FIELD_COUNT 20
#define CASE_COLONY_COUNT 3
#define GOODS_COUNT 16
#define GOODS_NAME_WORD_COUNT 20
#define TRIBE_COUNT 8
#define VILLAGE_RECORD 2
#define TRIBE_RECORD 3
#define COLONY_RECORD_BEFORE 2
#define NOT_SET 0x5a5a
#define OTHER_TRIBES_FIRST_COUNT 40
#define TERRAIN_PLANE_HANDLE 1

static const char BEYOND_COUNT_TEXT[] = "none";

/* The run-time library's `sprintf`, less Borland's `F` (far) size modifier, which the C
 * library here would read as a conversion of its own. The line the debug option builds
 * here is written nowhere; other groups' routines draw what it builds. */
extern int vsprintf(char *buffer, const char *format, __builtin_va_list arguments);
__attribute__((weak)) int sprintf_rtl(char *buffer, const char *format, ...)
{
    char near_format[0x100];
    __builtin_va_list arguments;
    unsigned from = 0;
    unsigned to = 0;
    int length;

    while (format[from] != 0 && to < sizeof near_format - 1) {
        near_format[to++] = format[from++];
        if (near_format[to - 1] == '%' && format[from] == 'F')
            from++;
    }
    near_format[to] = 0;
    __builtin_va_start(arguments, format);
    length = vsprintf(buffer, near_format, arguments);
    __builtin_va_end(arguments);
    return length;
}

/* The map is TRADE_MAP_WIDTH squares by TRADE_MAP_HEIGHT. Village record VILLAGE_RECORD and
 * tribe record TRIBE_RECORD are current. Before each case both lists of prices hold NOT_SET,
 * the colony number remembered is NOT_SET and colony record COLONY_RECORD_BEFORE is
 * current. Tribe N other than the case's has OTHER_TRIBES_FIRST_COUNT + N settlements. No
 * text is stored, and the text for goods G has the number G + 1.
 * case: the column step and the row step of each square of the ring around a colony (one
 *       signed byte each); the map's terrain; how many colonies exist (16-bit); the column,
 *       the row and the worker of each field of the first CASE_COLONY_COUNT colonies (one
 *       byte each); the village's column, row, size and flags; the tribe's level, muskets,
 *       herds of horses and settlements (one byte each); its horses, its silver, its drift
 *       for each kind of goods, the tribe's number and the debug options (16-bit each)
 * answer: what the village asks for each kind of goods, what it pays for each, the colony
 *         number remembered and the colony record chosen (16-bit each) */
struct trade_case {
    signed char field_column_steps[FIELD_STEPS];
    signed char field_row_steps[FIELD_STEPS];
    unsigned char terrain[TRADE_MAP_BYTES];
    i16 colony_count;
    struct {
        unsigned char x;
        unsigned char y;
        signed char workers[FIELD_COUNT];
    } colonies[CASE_COLONY_COUNT];
    unsigned char village_x;
    unsigned char village_y;
    unsigned char village_size;
    unsigned char village_flags;
    unsigned char level;
    signed char muskets;
    signed char horse_herds;
    unsigned char settlement_count;
    i16 horses;
    i16 silver_base;
    i16 drift[GOODS_COUNT];
    i16 tribe;
    i16 debug_options;
} __attribute__((packed));

static void apply_trade_case(const struct trade_case *given)
{
    static unsigned char terrain[TRADE_MAP_BYTES];
    int index;

    __builtin_memcpy(g_ring_dx, given->field_column_steps, FIELD_STEPS);
    __builtin_memcpy(g_ring_dy, given->field_row_steps, FIELD_STEPS);
    __builtin_memcpy(terrain, given->terrain, TRADE_MAP_BYTES);
    g_map_size.w = TRADE_MAP_WIDTH;
    g_map_size.h = TRADE_MAP_HEIGHT;
    memory_by_handle[TERRAIN_PLANE_HANDLE] = terrain;
    g_plane0_handle = TERRAIN_PLANE_HANDLE;
    g_plane0 = terrain;

    g_game.colony_count = given->colony_count;
    for (index = 0; index < CASE_COLONY_COUNT; index++) {
        g_colonies[index].x = given->colonies[index].x;
        g_colonies[index].y = given->colonies[index].y;
        __builtin_memcpy(g_colonies[index].slots, given->colonies[index].workers, FIELD_COUNT);
    }
    g_cur_colony_idx = NOT_SET;
    g_cur_colony_rec = &g_colonies[COLONY_RECORD_BEFORE];

    g_cur_settlement_rec = &g_settlements[VILLAGE_RECORD];
    g_cur_settlement_rec->x = given->village_x;
    g_cur_settlement_rec->y = given->village_y;
    g_cur_settlement_rec->size = given->village_size;
    g_cur_settlement_rec->flags = given->village_flags;

    g_cur_tribe = given->tribe;
    g_cur_tribe_rec = &g_tribes[TRIBE_RECORD];
    g_cur_tribe_rec->level = given->level;
    g_cur_tribe_rec->muskets = given->muskets;
    g_cur_tribe_rec->horse_herds = given->horse_herds;
    g_cur_tribe_rec->horses = given->horses;
    g_cur_tribe_rec->silver_base = given->silver_base;
    __builtin_memcpy(g_cur_tribe_rec->goods_drift, given->drift, sizeof given->drift);
    for (index = 0; index < TRIBE_COUNT; index++)
        g_tribe_settlement_count[index] = (unsigned char)(OTHER_TRIBES_FIRST_COUNT + index);
    g_tribe_settlement_count[given->tribe] = given->settlement_count;

    g_debug_flags = given->debug_options;
    g_text_count = 0;
    __builtin_memcpy(g_str_null, BEYOND_COUNT_TEXT, sizeof BEYOND_COUNT_TEXT);
    for (index = 0; index < GOODS_NAME_WORD_COUNT; index++)
        g_goods_name_word[index] = (i16)(index + 1);
    for (index = 0; index < GOODS_COUNT; index++) {
        g_native_sell[index] = NOT_SET;
        g_native_buy[index] = NOT_SET;
    }
}

static void run_indian_supply_and_demand_cases(void)
{
    static struct trade_case given;
    int goods;

    while (read_exactly(&given, sizeof given)) {
        apply_trade_case(&given);
        indian_supply_and_demand();
        for (goods = 0; goods < GOODS_COUNT; goods++)
            write_i16(g_native_sell[goods]);
        for (goods = 0; goods < GOODS_COUNT; goods++)
            write_i16(g_native_buy[goods]);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
    }
}

const struct oracle_runner native_trade_runners[] = {
    { "indian_supply_and_demand", run_indian_supply_and_demand_cases },
};
const unsigned native_trade_runner_count =
    sizeof native_trade_runners / sizeof native_trade_runners[0];
