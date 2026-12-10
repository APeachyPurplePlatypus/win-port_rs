/* pedia_entries.c -- oracle runner for the list of entries the encyclopedia shows.
 *
 * Each case is a script of ENTRY_STEPS steps run on one window, whose list starts empty.
 * The entries are made with the `new` stand-in of the vlist group. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"
#include "records.h"
#include "labels.h"

#define ENTRY_STEPS 24
#define WALKED_ENTRIES 32

enum entry_step {
    ADD,
    ENTRY,
    CURRENT,
    EMPTY,
    CHOOSE,
    COUNT,
    REMAKE,
    UNMAKE,
};

/* An item of the list as the original lays it out. */
struct list_item {
    void *value;
    struct list_item *next;
    struct list_item *prev;
};

extern void construct_list(VList *list) __asm__("_ZN5VListC1Ev");
extern void destroy_list(VList *list) __asm__("_ZN5VListD1Ev");
extern void free(void *block);
extern void construct_entry_list(VList *list) __asm__("_ZN10LinkedListI10PediaEntryEC1Ev");

/* The C-linkage name the destructor of the entries' list calls the list's own by. */
__attribute__((weak)) void VList_dtor(VList *list, int flag)
{
    (void)flag;
    destroy_list(list);
}

static int entries_held;

/* The C++ runtime's `delete`, as the window lets go of an entry. */
__attribute__((weak)) void __bdele_qnv_rtl(void *entry)
{
    entries_held--;
    free(entry);
}

static void write_entry(const PediaEntry *entry)
{
    write_truth(entry != 0);
    write_i16(entry ? entry->name : 0);
    write_i16(entry ? entry->category : 0);
    write_i16(entry ? entry->index : 0);
}

static void take_step(PediaWin *window, const i16 *step)
{
    switch (step[0]) {
    case ADD:
        PediaWin_AddString(window, step[1], step[2], step[3]);
        entries_held++;
        write_entry(0);
        return;
    case ENTRY: write_entry(PediaWin_Entry(window, step[1])); return;
    case CURRENT: write_entry(PediaWin_CurrentEntry(window)); return;
    case EMPTY: PediaWin_EmptyStringList(window); write_entry(0); return;
    case CHOOSE: window->sel = step[1]; write_entry(0); return;
    case COUNT: window->count = step[1]; write_entry(0); return;
    case REMAKE: construct_entry_list((VList *)window->list); write_entry(0); return;
    case UNMAKE: LinkedList_PediaEntry_dtor((VList *)window->list, 0); write_entry(0); return;
    }
    write_entry(0);
}

/* The entries from the head, where the cursor is among them (-1 for none), the chosen place,
 * the count, and how many entries are made and not let go of. */
static void write_window(const PediaWin *window)
{
    const VList *list = (const VList *)window->list;
    const struct list_item *item = (const struct list_item *)list->first;
    i16 cursor_place = -1;
    i16 place;

    for (place = 0; place < WALKED_ENTRIES; place++) {
        write_entry(item ? (const PediaEntry *)item->value : 0);
        if (item == 0)
            continue;
        if ((long)item == list->cur)
            cursor_place = place;
        item = item->next;
    }
    write_i16(cursor_place);
    write_i16(window->sel);
    write_i16(window->count);
    write_i16(entries_held);
}

/* case:   ENTRY_STEPS steps, each the step and three numbers (16-bit each)
 * answer: for each step, the entry it answers (a truth byte, then the name, the group and
 *         the place, 16-bit each), then the window as write_window writes it */
static void run_entry_cases(void)
{
    static PediaWin window;
    i16 steps[ENTRY_STEPS][4];
    int step;

    while (read_exactly(steps, sizeof steps)) {
        construct_list((VList *)window.list);
        window.sel = -1;
        window.count = 0;
        entries_held = 0;
        for (step = 0; step < ENTRY_STEPS; step++) {
            take_step(&window, steps[step]);
            write_window(&window);
        }
        PediaWin_EmptyStringList(&window);
        destroy_list((VList *)window.list);
    }
}

#define SORTED_ENTRIES 12
#define POOL_BYTES 160
#define DISPLAY_NAME_BYTES 80

extern void *malloc(unsigned size);
__attribute__((weak)) void *allocate_entries(unsigned size) __asm__("_Znaj");
void *allocate_entries(unsigned size) { return malloc(size); }
/* The check a modern compiler adds to `new[]`, which the oracle's counts never fail. */
__attribute__((weak)) void __cxa_throw_bad_array_new_length(void) {}

__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *end = destination;

    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) int STRCMP(const char *one, const char *other)
{
    while (*one != 0 && *one == *other) {
        one++;
        other++;
    }
    return (unsigned char)*one - (unsigned char)*other;
}

/* The run-time library's comparison ignoring case, as the C port's host gives it: letters
 * folded to small ones, bytes compared as unsigned. The cases leave out every difference
 * this choice would decide. */
__attribute__((weak)) int STRICMP(char *one, char *other)
{
    for (;;) {
        int one_byte = (unsigned char)*one++;
        int other_byte = (unsigned char)*other++;

        if (one_byte >= 'A' && one_byte <= 'Z')
            one_byte += 'a' - 'A';
        if (other_byte >= 'A' && other_byte <= 'Z')
            other_byte += 'a' - 'A';
        if (one_byte != other_byte || one_byte == 0)
            return one_byte - other_byte;
    }
}

/* case:   POOL_BYTES bytes of stored texts; the number of texts, the word for a forest and
 *         how many entries are listed (16-bit each); SORTED_ENTRIES entries, each a name,
 *         a group and a place (16-bit each), of which the first are listed
 * answer: the listed entries after sorting, from the head (16-bit each field), and the
 *         DISPLAY_NAME_BYTES bytes of the name kept last */
static void run_PediaWin_SortEntries_cases(void)
{
    static PediaWin window;
    static char pool[POOL_BYTES];
    struct {
        i16 text_count;
        i16 forest_word;
        i16 listed;
        i16 entries[SORTED_ENTRIES][3];
    } given;
    const struct list_item *item;
    int entry;

    while (read_exactly(pool, sizeof pool) && read_exactly(&given, sizeof given)) {
        g_text_pool.ptr = pool;
        g_text_count = given.text_count;
        g_str_null[0] = 0;
        g_feature_words[FEATURE_FOREST] = given.forest_word;
        for (entry = 0; entry < DISPLAY_NAME_BYTES; entry++)
            g_display_name_buf[entry] = 0;
        construct_list((VList *)window.list);
        for (entry = 0; entry < given.listed; entry++)
            PediaWin_AddString(&window, given.entries[entry][0], given.entries[entry][1],
                               given.entries[entry][2]);
        window.count = given.listed;
        PediaWin_SortEntries(&window);
        item = (const struct list_item *)((const VList *)window.list)->first;
        for (; item != 0; item = item->next)
            write_exactly(item->value, sizeof(PediaEntry));
        write_exactly(g_display_name_buf, DISPLAY_NAME_BYTES);
        PediaWin_EmptyStringList(&window);
        destroy_list((VList *)window.list);
    }
}

#define FILLED_GOODS 16
#define FILLED_UNIT_TYPES 0x17
#define FILLED_TERRAIN_KINDS 0x1d
#define FILLED_SPECIALTIES 0x1c
#define FILLED_BUILDINGS 0x2a
#define FILLED_FATHERS 25
#define FILLED_CONCEPTS 30
#define STALE_NAME 0
#define STALE_GROUP 9

/* case:   POOL_BYTES bytes of stored texts; the number of texts, the group listed, the
 *         wanted place, the chosen place before, how many concepts there are and how many
 *         entries are listed before (16-bit each); the name of each goods, unit type, terrain kind, speciality, building,
 *         founding father and concept the routine reads (16-bit each)
 * answer: the count, the chosen place (16-bit each), the listed entries from the head
 *         (16-bit each field), and the DISPLAY_NAME_BYTES bytes of the name kept last */
static void run_PediaWin_FillStringList_cases(void)
{
    static PediaWin window;
    static char pool[POOL_BYTES];
    struct {
        i16 text_count, group, wanted, chosen, concepts, stale_entries;
        i16 goods[FILLED_GOODS];
        i16 unit_types[FILLED_UNIT_TYPES];
        i16 terrain_kinds[FILLED_TERRAIN_KINDS];
        i16 specialties[FILLED_SPECIALTIES];
        i16 buildings[FILLED_BUILDINGS];
        i16 fathers[FILLED_FATHERS];
        i16 concepts_named[FILLED_CONCEPTS];
    } given;
    const struct list_item *item;
    int entry;

    while (read_exactly(pool, sizeof pool) && read_exactly(&given, sizeof given)) {
        g_text_pool.ptr = pool;
        g_text_count = given.text_count;
        g_str_null[0] = 0;
        for (entry = 0; entry < DISPLAY_NAME_BYTES; entry++)
            g_display_name_buf[entry] = 0;
        for (entry = 0; entry < FILLED_GOODS; entry++)
            g_goods_name_word[entry] = given.goods[entry];
        for (entry = 0; entry < FILLED_UNIT_TYPES; entry++)
            g_unit_types[entry].name = given.unit_types[entry];
        for (entry = 0; entry < FILLED_TERRAIN_KINDS; entry++)
            g_terrain_rows[entry].name = given.terrain_kinds[entry];
        for (entry = 0; entry < FILLED_SPECIALTIES; entry++)
            g_spec_recs[entry].name = given.specialties[entry];
        for (entry = 0; entry < FILLED_BUILDINGS; entry++)
            g_buildings[entry].name = given.buildings[entry];
        for (entry = 0; entry < FILLED_FATHERS; entry++)
            g_fathers[entry].name = given.fathers[entry];
        for (entry = 0; entry < FILLED_CONCEPTS; entry++)
            g_pedia_word[entry] = given.concepts_named[entry];
        g_pedia_count = given.concepts;
        construct_list((VList *)window.list);
        window.kind = given.group;
        window.wanted = given.wanted;
        window.sel = given.chosen;
        for (entry = 0; entry < given.stale_entries; entry++)
            PediaWin_AddString(&window, STALE_NAME, STALE_GROUP, entry);
        PediaWin_FillStringList(&window);
        write_i16(window.count);
        write_i16(window.sel);
        item = (const struct list_item *)((const VList *)window.list)->first;
        for (; item != 0; item = item->next)
            write_exactly(item->value, sizeof(PediaEntry));
        write_exactly(g_display_name_buf, DISPLAY_NAME_BYTES);
        PediaWin_EmptyStringList(&window);
        destroy_list((VList *)window.list);
    }
}

const struct oracle_runner pedia_entries_runners[] = {
    { "PediaWin_FillStringList", run_PediaWin_FillStringList_cases },
    { "PediaWin_SortEntries", run_PediaWin_SortEntries_cases },
    { "PediaEntries", run_entry_cases },
};
const unsigned pedia_entries_runner_count =
    sizeof pedia_entries_runners / sizeof pedia_entries_runners[0];
