/* names.c -- oracle runners for the routines that look up what a nation or a construction
 * item is called, add a stored text to a line, and store the names and numbers a message
 * mentions.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* Stand-ins for the two routines of the 1995 runtime library that these routines call. They
 * follow the C port's src/host/borland_rtl.c. */
__attribute__((weak)) char *STRCAT(char *destination, char *source)
{
    char *end = destination;

    while (*end != 0)
        end++;
    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *out = destination;

    while ((*out++ = *source++) != 0)
        ;
    return destination;
}

#define BEYOND_COUNT_TEXT_BYTES 5
#define ANSWER_FROM_BEYOND_COUNT_TEXT (-1)

#define LINE_BYTES 24

/* The next two add a fixed piece to a line.
 * case: the line buffer's LINE_BYTES bytes
 * answer: the same bytes afterwards */
static void run_piece_cases(void (*add_piece)(char *))
{
    char line[LINE_BYTES];

    while (read_exactly(line, sizeof line)) {
        add_piece(line);
        write_exactly(line, sizeof line);
    }
}

static void run_period_string_cases(void) { run_piece_cases(period_string); }
static void run_plus_string_cases(void) { run_piece_cases(plus_string); }

#define SAY_STRING_POOL_BYTES 32

/* case: the pool's SAY_STRING_POOL_BYTES bytes, the count of stored texts (16-bit), the
 *       BEYOND_COUNT_TEXT_BYTES bytes of the text for a number past the count, the line
 *       buffer's LINE_BYTES bytes, the number of the text to add (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_string_cases(void)
{
    static char pool[SAY_STRING_POOL_BYTES];
    i16 count;
    char line[LINE_BYTES];
    i16 number;

    g_text_pool.ptr = pool;
    while (read_exactly(pool, sizeof pool) && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(line, sizeof line) && read_exactly(&number, sizeof number)) {
        g_text_count = count;
        say_string(line, number);
        write_exactly(line, sizeof line);
    }
}

#define TRIBE_NAME_COUNT 8
#define MISC_WORD_COUNT 221
#define TRIBE_NAME_PATTERN_SALT 11
#define NATION_ADJECTIVE_PATTERN_SALT 13
#define MISC_WORD_PATTERN_SALT 17

/* The next two read name tables filled with their patterns.
 * case: the game's flags, the player's nation, the mother country, the nation asked about
 *       (16-bit each)
 * answer: the text number (16-bit) */
static void run_nation_word_cases(int (*look_up)(int))
{
    i16 game_flags;
    i16 player_nation;
    i16 mother_country;
    i16 nation;

    fill_with_pattern(g_tribe, TRIBE_NAME_COUNT * sizeof(TribeName), TRIBE_NAME_PATTERN_SALT);
    fill_with_pattern(g_nation_adjective, EUROPEAN_NATION_COUNT * sizeof(i16),
                      NATION_ADJECTIVE_PATTERN_SALT);
    fill_with_pattern(g_misc_words, MISC_WORD_COUNT * sizeof(i16), MISC_WORD_PATTERN_SALT);
    while (read_exactly(&game_flags, sizeof game_flags)
           && read_exactly(&player_nation, sizeof player_nation)
           && read_exactly(&mother_country, sizeof mother_country)
           && read_exactly(&nation, sizeof nation)) {
        g_game.game_flags = game_flags;
        g_game.player_nation = player_nation;
        g_game.mother_country_idx = mother_country;
        write_i16(look_up(nation));
    }
}

static void run_get_name_cases(void) { run_nation_word_cases(get_name); }
static void run_get_adjective_cases(void) { run_nation_word_cases(get_adjective); }

#define BUILDING_COUNT 42
#define UNIT_TYPE_COUNT 24
#define PRODUCTION_POOL_BYTES 256

/* case: the building table, the unit-type table, the misc words, the pool's
 *       PRODUCTION_POOL_BYTES bytes, the count of stored texts (16-bit), the
 *       BEYOND_COUNT_TEXT_BYTES bytes of the text for a number past the count, the
 *       construction item (16-bit)
 * answer: where in the pool the name starts, or ANSWER_FROM_BEYOND_COUNT_TEXT (16-bit); its
 *         length (16-bit) */
static void run_get_production_name_cases(void)
{
    static char pool[PRODUCTION_POOL_BYTES];
    i16 count;
    i16 item;
    char *name;

    g_text_pool.ptr = pool;
    while (read_exactly(g_buildings, BUILDING_COUNT * sizeof(BuildingRec))
           && read_exactly(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType))
           && read_exactly(g_misc_words, MISC_WORD_COUNT * sizeof(i16))
           && read_exactly(pool, sizeof pool) && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(&item, sizeof item)) {
        g_text_count = count;
        name = get_production_name(item);
        write_i16(name == g_str_null ? ANSWER_FROM_BEYOND_COUNT_TEXT : (int)(name - pool));
        write_i16((int)__builtin_strlen(name));
    }
}

/* The generated header leaves this one routine out; this is its own file's signature. */
extern void set_name_slot_1048_de36(int i, char *s);

#define NAME_SLOT_COUNT 7
#define NAME_SLOT_BYTES 80
#define NUMBER_SLOT_COUNT 6
#define NAME_ARGUMENT_BYTES 96

static void write_message_slots(void)
{
    write_exactly(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES);
    write_exactly(g_text_args, NUMBER_SLOT_COUNT * sizeof(long));
}

static int read_message_slots(void)
{
    return read_exactly(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES)
           && read_exactly(g_text_args, NUMBER_SLOT_COUNT * sizeof(long));
}

/* The next eight store a name.
 * case: the name slots' bytes, the number slots (32-bit each), the slot (16-bit), the
 *       NAME_ARGUMENT_BYTES bytes the name is at the start of
 * answer: the name slots' bytes and the number slots afterwards */
static void run_name_slot_cases(void (*store_name)(int, char *))
{
    i16 slot;
    char name[NAME_ARGUMENT_BYTES];

    while (read_message_slots() && read_exactly(&slot, sizeof slot)
           && read_exactly(name, sizeof name)) {
        store_name(slot, name);
        write_message_slots();
    }
}

static void run_set_name_slot_cases(void) { run_name_slot_cases(set_name_slot); }
static void run_set_name_slot_1008_cdca_cases(void) { run_name_slot_cases(set_name_slot_1008_cdca); }
static void run_set_name_slot_1010_e658_cases(void) { run_name_slot_cases(set_name_slot_1010_e658); }
static void run_set_name_slot_1018_b3f6_cases(void) { run_name_slot_cases(set_name_slot_1018_b3f6); }
static void run_set_name_slot_1020_a94a_cases(void) { run_name_slot_cases(set_name_slot_1020_a94a); }
static void run_set_name_slot_1028_e412_cases(void) { run_name_slot_cases(set_name_slot_1028_e412); }
static void run_set_name_slot_1038_8775_cases(void) { run_name_slot_cases(set_name_slot_1038_8775); }
static void run_set_name_slot_1048_de36_cases(void) { run_name_slot_cases(set_name_slot_1048_de36); }

/* The next five store a number.
 * case: the name slots' bytes, the number slots (32-bit each), the slot (16-bit), the
 *       number (16-bit)
 * answer: the name slots' bytes and the number slots afterwards */
static void run_number_slot_cases(void (*store_number)(int, int))
{
    i16 slot;
    i16 number;

    while (read_message_slots() && read_exactly(&slot, sizeof slot)
           && read_exactly(&number, sizeof number)) {
        store_number(slot, number);
        write_message_slots();
    }
}

static void run_set_text_arg_i_1010_ebb0_cases(void) { run_number_slot_cases(set_text_arg_i_1010_ebb0); }
static void run_set_text_arg_i_1020_a926_cases(void) { run_number_slot_cases(set_text_arg_i_1020_a926); }
static void run_set_text_arg_i_1030_eb46_cases(void) { run_number_slot_cases(set_text_arg_i_1030_eb46); }
static void run_set_text_arg_i_1038_86cc_cases(void) { run_number_slot_cases(set_text_arg_i_1038_86cc); }
static void run_set_text_arg_i_1048_db6a_cases(void) { run_number_slot_cases(set_text_arg_i_1048_db6a); }

const struct oracle_runner names_runners[] = {
    { "period_string", run_period_string_cases },
    { "plus_string", run_plus_string_cases },
    { "say_string", run_say_string_cases },
    { "get_name", run_get_name_cases },
    { "get_adjective", run_get_adjective_cases },
    { "get_production_name", run_get_production_name_cases },
    { "set_name_slot", run_set_name_slot_cases },
    { "set_name_slot_1008_cdca", run_set_name_slot_1008_cdca_cases },
    { "set_name_slot_1010_e658", run_set_name_slot_1010_e658_cases },
    { "set_name_slot_1018_b3f6", run_set_name_slot_1018_b3f6_cases },
    { "set_name_slot_1020_a94a", run_set_name_slot_1020_a94a_cases },
    { "set_name_slot_1028_e412", run_set_name_slot_1028_e412_cases },
    { "set_name_slot_1038_8775", run_set_name_slot_1038_8775_cases },
    { "set_name_slot_1048_de36", run_set_name_slot_1048_de36_cases },
    { "set_text_arg_i_1010_ebb0", run_set_text_arg_i_1010_ebb0_cases },
    { "set_text_arg_i_1020_a926", run_set_text_arg_i_1020_a926_cases },
    { "set_text_arg_i_1030_eb46", run_set_text_arg_i_1030_eb46_cases },
    { "set_text_arg_i_1038_86cc", run_set_text_arg_i_1038_86cc_cases },
    { "set_text_arg_i_1048_db6a", run_set_text_arg_i_1048_db6a_cases },
};
const unsigned names_runner_count = sizeof names_runners / sizeof names_runners[0];
