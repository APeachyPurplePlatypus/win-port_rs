/* event_tables.c -- oracle runners for the routines that name, for a window, the routine
 * it calls for each thing that happens to it.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

typedef unsigned int handler_ref;

extern void *set_on_lbutton_down_1060_6203(EventTable *table, void *fn);

/* case: the routine named for each event in the table's order, then the routine the
 *       setter is given (32-bit each)
 * answer: the routine the setter gives, then the routine named for each event (32-bit
 *         each) */
static void run_setter_cases(void *(*set_handler)(EventTable *, void *))
{
    EventTable table;
    handler_ref given;
    handler_ref before;

    while (read_exactly(&table, sizeof table) && read_exactly(&given, sizeof given)) {
        before = (handler_ref)set_handler(&table, (void *)given);
        write_exactly(&before, sizeof before);
        write_exactly(&table, sizeof table);
    }
}

/* case: the routine named for each event in the table's order (32-bit each)
 * answer: the routine named for each event afterwards (32-bit each) */
static void run_clearing_cases(void (*clear)(EventTable *))
{
    EventTable table;

    while (read_exactly(&table, sizeof table)) {
        clear(&table);
        write_exactly(&table, sizeof table);
    }
}

#define SETTER_RUNNER(routine) \
    static void run_##routine##_cases(void) { run_setter_cases(routine); }
#define CLEARING_RUNNER(routine) \
    static void run_##routine##_cases(void) { run_clearing_cases(routine); }

SETTER_RUNNER(set_on_char)
SETTER_RUNNER(set_on_close_1010_e883)
SETTER_RUNNER(set_on_close_1040_a7bc)
SETTER_RUNNER(set_on_close_1048_df3e)
SETTER_RUNNER(set_on_close_1050_8ef2)
SETTER_RUNNER(set_on_close_1058_b9cf)
SETTER_RUNNER(set_on_close_1060_6726)
SETTER_RUNNER(set_on_keydown_1010_2a1b)
SETTER_RUNNER(set_on_keydown_1010_e36f)
SETTER_RUNNER(set_on_keydown_1020_ab92)
SETTER_RUNNER(set_on_keydown_1038_e240)
SETTER_RUNNER(set_on_keydown_1040_abfe)
SETTER_RUNNER(set_on_keydown_1048_dceb)
SETTER_RUNNER(set_on_keydown_1058_c307)
SETTER_RUNNER(set_on_keydown_1060_629f)
SETTER_RUNNER(set_on_keydown_1060_867d)
SETTER_RUNNER(set_on_keydown_after_1008_da94)
SETTER_RUNNER(set_on_keydown_after_1010_2cdd)
SETTER_RUNNER(set_on_keydown_after_1040_ab75)
SETTER_RUNNER(set_on_keydown_after_1050_8544)
SETTER_RUNNER(set_on_keydown_after_1058_bc70)
SETTER_RUNNER(set_on_keydown_after_1060_675f)
SETTER_RUNNER(set_on_lbutton_down_1010_29e2)
SETTER_RUNNER(set_on_lbutton_down_1010_e7d8)
SETTER_RUNNER(set_on_lbutton_down_1020_ab20)
SETTER_RUNNER(set_on_lbutton_down_1030_e522)
SETTER_RUNNER(set_on_lbutton_down_1038_e060)
SETTER_RUNNER(set_on_lbutton_down_1040_ac37)
SETTER_RUNNER(set_on_lbutton_down_1048_decc)
SETTER_RUNNER(set_on_lbutton_down_1050_8eb9)
SETTER_RUNNER(set_on_lbutton_down_1058_c2ce)
SETTER_RUNNER(set_on_lbutton_down_1060_6203)
SETTER_RUNNER(set_on_lbutton_down_1060_8644)
SETTER_RUNNER(set_on_lbutton_up_1038_e099)
SETTER_RUNNER(set_on_lbutton_up_1048_d9fc)
SETTER_RUNNER(set_on_lclick_1008_da22)
SETTER_RUNNER(set_on_lclick_1010_2c6b)
SETTER_RUNNER(set_on_lclick_1040_ab03)
SETTER_RUNNER(set_on_lclick_1048_da6c)
SETTER_RUNNER(set_on_lclick_1050_8f80)
SETTER_RUNNER(set_on_lclick_1058_bdb7)
SETTER_RUNNER(set_on_ldblclk)
SETTER_RUNNER(set_on_mousemove_1010_e7a1)
SETTER_RUNNER(set_on_mousemove_1038_e126)
SETTER_RUNNER(set_on_mousemove_1048_da35)
SETTER_RUNNER(set_on_mousemove_1058_bf13)
SETTER_RUNNER(set_on_move)
SETTER_RUNNER(set_on_rbutton_down_1010_e811)
SETTER_RUNNER(set_on_rbutton_down_1020_ab59)
SETTER_RUNNER(set_on_rbutton_down_1038_e0d2)
SETTER_RUNNER(set_on_rbutton_down_1048_df05)
SETTER_RUNNER(set_on_rbutton_down_1060_623c)
SETTER_RUNNER(set_on_rclick_1008_da5b)
SETTER_RUNNER(set_on_rclick_1010_2ca4)
SETTER_RUNNER(set_on_rclick_1040_ab3c)
SETTER_RUNNER(set_on_rclick_1050_8fb9)
SETTER_RUNNER(set_on_rclick_1058_bdf0)
SETTER_RUNNER(set_on_restore)
SETTER_RUNNER(set_on_size)
CLEARING_RUNNER(ClearEventTable_1008_ea88)
CLEARING_RUNNER(ClearEventTable_1010_3036)
CLEARING_RUNNER(ClearEventTable_1010_f196)
CLEARING_RUNNER(ClearEventTable_1020_b1d2)
CLEARING_RUNNER(ClearEventTable_1030_f353)
CLEARING_RUNNER(ClearEventTable_1038_8c71)
CLEARING_RUNNER(ClearEventTable_1040_b461)
CLEARING_RUNNER(ClearEventTable_1048_ee9c)
CLEARING_RUNNER(ClearEventTable_1050_967e)
CLEARING_RUNNER(ClearEventTable_1058_c8a5)
CLEARING_RUNNER(ClearEventTable_1060_6d0a)
CLEARING_RUNNER(ClearEventTable_1060_8b2b)
CLEARING_RUNNER(ClearEventTable_1060_acb2)

/* A table made and let go of, as for a clearing. */
extern void make_event_table(EventTable *table) __asm__("_ZN10EventTableC1Ev");
extern void unmake_event_table(EventTable *table) __asm__("_ZN10EventTableD1Ev");
static void run_EventTable_ctor_1008_e46f_cases(void) { run_clearing_cases(make_event_table); }
static void run_EventTable_dtor_1008_e4b1_cases(void) { run_clearing_cases(unmake_event_table); }

const struct oracle_runner event_tables_runners[] = {
    { "set_on_char", run_set_on_char_cases },
    { "set_on_close_1010_e883", run_set_on_close_1010_e883_cases },
    { "set_on_close_1040_a7bc", run_set_on_close_1040_a7bc_cases },
    { "set_on_close_1048_df3e", run_set_on_close_1048_df3e_cases },
    { "set_on_close_1050_8ef2", run_set_on_close_1050_8ef2_cases },
    { "set_on_close_1058_b9cf", run_set_on_close_1058_b9cf_cases },
    { "set_on_close_1060_6726", run_set_on_close_1060_6726_cases },
    { "set_on_keydown_1010_2a1b", run_set_on_keydown_1010_2a1b_cases },
    { "set_on_keydown_1010_e36f", run_set_on_keydown_1010_e36f_cases },
    { "set_on_keydown_1020_ab92", run_set_on_keydown_1020_ab92_cases },
    { "set_on_keydown_1038_e240", run_set_on_keydown_1038_e240_cases },
    { "set_on_keydown_1040_abfe", run_set_on_keydown_1040_abfe_cases },
    { "set_on_keydown_1048_dceb", run_set_on_keydown_1048_dceb_cases },
    { "set_on_keydown_1058_c307", run_set_on_keydown_1058_c307_cases },
    { "set_on_keydown_1060_629f", run_set_on_keydown_1060_629f_cases },
    { "set_on_keydown_1060_867d", run_set_on_keydown_1060_867d_cases },
    { "set_on_keydown_after_1008_da94", run_set_on_keydown_after_1008_da94_cases },
    { "set_on_keydown_after_1010_2cdd", run_set_on_keydown_after_1010_2cdd_cases },
    { "set_on_keydown_after_1040_ab75", run_set_on_keydown_after_1040_ab75_cases },
    { "set_on_keydown_after_1050_8544", run_set_on_keydown_after_1050_8544_cases },
    { "set_on_keydown_after_1058_bc70", run_set_on_keydown_after_1058_bc70_cases },
    { "set_on_keydown_after_1060_675f", run_set_on_keydown_after_1060_675f_cases },
    { "set_on_lbutton_down_1010_29e2", run_set_on_lbutton_down_1010_29e2_cases },
    { "set_on_lbutton_down_1010_e7d8", run_set_on_lbutton_down_1010_e7d8_cases },
    { "set_on_lbutton_down_1020_ab20", run_set_on_lbutton_down_1020_ab20_cases },
    { "set_on_lbutton_down_1030_e522", run_set_on_lbutton_down_1030_e522_cases },
    { "set_on_lbutton_down_1038_e060", run_set_on_lbutton_down_1038_e060_cases },
    { "set_on_lbutton_down_1040_ac37", run_set_on_lbutton_down_1040_ac37_cases },
    { "set_on_lbutton_down_1048_decc", run_set_on_lbutton_down_1048_decc_cases },
    { "set_on_lbutton_down_1050_8eb9", run_set_on_lbutton_down_1050_8eb9_cases },
    { "set_on_lbutton_down_1058_c2ce", run_set_on_lbutton_down_1058_c2ce_cases },
    { "set_on_lbutton_down_1060_6203", run_set_on_lbutton_down_1060_6203_cases },
    { "set_on_lbutton_down_1060_8644", run_set_on_lbutton_down_1060_8644_cases },
    { "set_on_lbutton_up_1038_e099", run_set_on_lbutton_up_1038_e099_cases },
    { "set_on_lbutton_up_1048_d9fc", run_set_on_lbutton_up_1048_d9fc_cases },
    { "set_on_lclick_1008_da22", run_set_on_lclick_1008_da22_cases },
    { "set_on_lclick_1010_2c6b", run_set_on_lclick_1010_2c6b_cases },
    { "set_on_lclick_1040_ab03", run_set_on_lclick_1040_ab03_cases },
    { "set_on_lclick_1048_da6c", run_set_on_lclick_1048_da6c_cases },
    { "set_on_lclick_1050_8f80", run_set_on_lclick_1050_8f80_cases },
    { "set_on_lclick_1058_bdb7", run_set_on_lclick_1058_bdb7_cases },
    { "set_on_ldblclk", run_set_on_ldblclk_cases },
    { "set_on_mousemove_1010_e7a1", run_set_on_mousemove_1010_e7a1_cases },
    { "set_on_mousemove_1038_e126", run_set_on_mousemove_1038_e126_cases },
    { "set_on_mousemove_1048_da35", run_set_on_mousemove_1048_da35_cases },
    { "set_on_mousemove_1058_bf13", run_set_on_mousemove_1058_bf13_cases },
    { "set_on_move", run_set_on_move_cases },
    { "set_on_rbutton_down_1010_e811", run_set_on_rbutton_down_1010_e811_cases },
    { "set_on_rbutton_down_1020_ab59", run_set_on_rbutton_down_1020_ab59_cases },
    { "set_on_rbutton_down_1038_e0d2", run_set_on_rbutton_down_1038_e0d2_cases },
    { "set_on_rbutton_down_1048_df05", run_set_on_rbutton_down_1048_df05_cases },
    { "set_on_rbutton_down_1060_623c", run_set_on_rbutton_down_1060_623c_cases },
    { "set_on_rclick_1008_da5b", run_set_on_rclick_1008_da5b_cases },
    { "set_on_rclick_1010_2ca4", run_set_on_rclick_1010_2ca4_cases },
    { "set_on_rclick_1040_ab3c", run_set_on_rclick_1040_ab3c_cases },
    { "set_on_rclick_1050_8fb9", run_set_on_rclick_1050_8fb9_cases },
    { "set_on_rclick_1058_bdf0", run_set_on_rclick_1058_bdf0_cases },
    { "set_on_restore", run_set_on_restore_cases },
    { "set_on_size", run_set_on_size_cases },
    { "EventTable_ctor_1008_e46f", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_dtor_1008_e4b1", run_EventTable_dtor_1008_e4b1_cases },
    /* Each module's copy: the C port links one, compiled from the same source as every
     * copy. */
    { "EventTable_ctor_1010_2e09", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1010_f11f", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1020_b127", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1030_f2dd", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1038_8bd9", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1040_b3eb", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1048_ee5a", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1050_963c", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1058_c82f", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1060_6ca7", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1060_8a29", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_ctor_1068_e690", run_EventTable_ctor_1008_e46f_cases },
    { "EventTable_dtor_1010_2e4b", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1010_f0eb", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1020_b19e", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1030_f31f", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1038_8ff8", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1040_b42d", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1048_ee26", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1050_9518", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1058_c871", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1060_70a2", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1060_8a6b", run_EventTable_dtor_1008_e4b1_cases },
    { "EventTable_dtor_1068_e6d2", run_EventTable_dtor_1008_e4b1_cases },
    { "ClearEventTable_1008_ea88", run_ClearEventTable_1008_ea88_cases },
    { "ClearEventTable_1010_3036", run_ClearEventTable_1010_3036_cases },
    { "ClearEventTable_1010_f196", run_ClearEventTable_1010_f196_cases },
    { "ClearEventTable_1020_b1d2", run_ClearEventTable_1020_b1d2_cases },
    { "ClearEventTable_1030_f353", run_ClearEventTable_1030_f353_cases },
    { "ClearEventTable_1038_8c71", run_ClearEventTable_1038_8c71_cases },
    { "ClearEventTable_1040_b461", run_ClearEventTable_1040_b461_cases },
    { "ClearEventTable_1048_ee9c", run_ClearEventTable_1048_ee9c_cases },
    { "ClearEventTable_1050_967e", run_ClearEventTable_1050_967e_cases },
    { "ClearEventTable_1058_c8a5", run_ClearEventTable_1058_c8a5_cases },
    { "ClearEventTable_1060_6d0a", run_ClearEventTable_1060_6d0a_cases },
    { "ClearEventTable_1060_8b2b", run_ClearEventTable_1060_8b2b_cases },
    { "ClearEventTable_1060_acb2", run_ClearEventTable_1060_acb2_cases },
};
const unsigned event_tables_runner_count =
    sizeof event_tables_runners / sizeof event_tables_runners[0];
