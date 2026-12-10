/* pedia_entries.c -- oracle runner for the list of entries the encyclopedia shows.
 *
 * Each case is a script of ENTRY_STEPS steps run on one window, whose list starts empty.
 * The entries are made with the `new` stand-in of the vlist group. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"
#include "records.h"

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

const struct oracle_runner pedia_entries_runners[] = {
    { "PediaEntries", run_entry_cases },
};
const unsigned pedia_entries_runner_count =
    sizeof pedia_entries_runners / sizeof pedia_entries_runners[0];
