/* vlist.c -- oracle runner for the list the game keeps values in, linked both ways, with a
 * cursor.
 *
 * Each case is a script of LIST_STEPS steps run on one list, which starts empty. See
 * oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

#define LIST_STEPS 24
#define WALKED_ITEMS 32

enum list_step {
    ADD,
    INSERT,
    HEAD,
    NEXT,
    REMOVE,
    COUNT,
    IS_EMPTY,
    CLEAR,
    REMAKE,
    HEAD_1060,
    NEXT_1060,
    ADD_1060,
};

/* An item as the original lays it out. */
struct list_item {
    void *value;
    struct list_item *next;
    struct list_item *prev;
};

extern void VList_Add(VList *list, void *value);
extern void VList_insert(VList *list, void *value);
extern void *VList_Head(VList *list);
extern void *VList_Next(VList *list);
extern void VList_Remove(VList *list);
extern int VList_Count(VList *list);
extern int VList_IsEmpty(VList *list);
extern void VList_ClearList(VList *list);
extern void *VList_Head_1060_68db(VList *list);
extern void *VList_Next_1060_68fb(VList *list);
extern void VList_Add_1060_693c(VList *list, void *value);
extern void construct_list(VList *list) __asm__("_ZN5VListC1Ev");
extern void destroy_list(VList *list) __asm__("_ZN5VListD1Ev");

/* The C++ runtime the original's `new` and `delete` call, which the oracle, linked as C, lacks. */
extern void *malloc(unsigned size);
extern void free(void *block);
__attribute__((weak)) void *allocate_item(unsigned size) __asm__("_Znwj");
__attribute__((weak)) void release_item(void *item) __asm__("_ZdlPv");

void *allocate_item(unsigned size) { return malloc(size); }
void release_item(void *item) { free(item); }

static i16 value_number(void *value) { return (i16)(long)value; }
static void *value_of(i16 number) { return (void *)(long)number; }

static i16 take_step(VList *list, i16 step, i16 number)
{
    switch (step) {
    case ADD: VList_Add(list, value_of(number)); return 0;
    case INSERT: VList_insert(list, value_of(number)); return 0;
    case HEAD: return value_number(VList_Head(list));
    case NEXT: return value_number(VList_Next(list));
    case REMOVE: VList_Remove(list); return 0;
    case COUNT: return (i16)VList_Count(list);
    case IS_EMPTY: return (i16)VList_IsEmpty(list);
    case CLEAR: VList_ClearList(list); return 0;
    case REMAKE: destroy_list(list); construct_list(list); return 0;
    case HEAD_1060: return value_number(VList_Head_1060_68db(list));
    case NEXT_1060: return value_number(VList_Next_1060_68fb(list));
    case ADD_1060: VList_Add_1060_693c(list, value_of(number)); return 0;
    }
    return 0;
}

/* The items from the head, each linked to the one before it; where the cursor is among them,
 * -1 for none; the last item's value; the values walked back from the last, each weighted by
 * its place. */
static void write_list(const VList *list)
{
    const struct list_item *item = (const struct list_item *)list->first;
    const struct list_item *before = 0;
    i16 walked[WALKED_ITEMS] = { 0 };
    i16 cursor_place = -1;
    i16 place;
    unsigned short backwards = 0;

    for (place = 0; item != 0 && place < WALKED_ITEMS; place++) {
        walked[place] = value_number(item->value);
        if (item->prev != before)
            walked[place] ^= 0x4000;
        if ((long)item == list->cur)
            cursor_place = place;
        before = item;
        item = item->next;
    }
    item = (const struct list_item *)list->last;
    for (place = 1; item != 0 && place <= WALKED_ITEMS; place++) {
        backwards += (unsigned short)(value_number(item->value) * place);
        item = item->prev;
    }
    write_exactly(walked, sizeof walked);
    write_i16(cursor_place);
    write_i16(list->last ? value_number(((const struct list_item *)list->last)->value) : -1);
    write_i16((i16)backwards);
}

/* case:   LIST_STEPS steps, each the step and the value it is given (16-bit each)
 * answer: for each step, what it answers (16-bit), then the list as write_list writes it */
static void run_list_cases(void)
{
    i16 steps[LIST_STEPS][2];
    VList list;
    int step;

    while (read_exactly(steps, sizeof steps)) {
        construct_list(&list);
        for (step = 0; step < LIST_STEPS; step++) {
            write_i16(take_step(&list, steps[step][0], steps[step][1]));
            write_list(&list);
        }
        destroy_list(&list);
    }
}

const struct oracle_runner vlist_runners[] = {
    { "VList", run_list_cases },
};
const unsigned vlist_runner_count = sizeof vlist_runners / sizeof vlist_runners[0];
