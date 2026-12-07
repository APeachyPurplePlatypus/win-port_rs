/* message_arguments.c -- oracle runners for the routines that set the names and numbers a
 * message is filled in with.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* A stand-in for the routine of the 1995 runtime library that the name setters call. It
 * follows the C port's src/host/borland_rtl.c. */
__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *out = destination;

    while ((*out++ = *source++) != 0)
        ;
    return destination;
}

/* The shared header does not declare this one. */
extern void set_name_slot_1048_de36(int i, char *s);

#define NAME_SLOT_COUNT 7
#define NAME_SLOT_BYTES 80
#define NUMBER_COUNT 6
#define NAME_BYTES 100
#define NAME_SLOTS_PATTERN_SALT 61
#define NUMBERS_PATTERN_SALT 67

/* Before each case the name slots hold their pattern.
 * case: the slot (16-bit), the name in NAME_BYTES bytes, ended by a zero byte
 * answer: every byte of the name slots */
static void run_name_cases(void (*set_name)(int, char *))
{
    i16 slot;
    char name[NAME_BYTES];

    while (read_exactly(&slot, sizeof slot) && read_exactly(name, sizeof name)) {
        fill_with_pattern(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES,
                          NAME_SLOTS_PATTERN_SALT);
        set_name(slot, name);
        write_exactly(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES);
    }
}

/* The number setters differ in the type of the number they take, so there is one runner
 * for each type. Before each case the numbers hold their pattern.
 * case: which number to set (16-bit), the number (32-bit), which the runner hands over as
 *       the routine's own type
 * answer: every one of the message's numbers (32-bit each) */
#define DEFINE_NUMBER_RUNNER(runner, number_type)                                  \
    static void runner(void (*set_number)(int, number_type))                       \
    {                                                                              \
        i16 index;                                                                 \
        i32 number;                                                                \
                                                                                   \
        while (read_exactly(&index, sizeof index) && read_exactly(&number, sizeof number)) { \
            fill_with_pattern(g_text_args, NUMBER_COUNT * sizeof(long), NUMBERS_PATTERN_SALT); \
            set_number(index, (number_type)number);                                \
            write_exactly(g_text_args, NUMBER_COUNT * sizeof(long));               \
        }                                                                          \
    }

DEFINE_NUMBER_RUNNER(run_int_cases, int)
DEFINE_NUMBER_RUNNER(run_byte_cases, unsigned char)
DEFINE_NUMBER_RUNNER(run_char_cases, char)
DEFINE_NUMBER_RUNNER(run_long_cases, long)
DEFINE_NUMBER_RUNNER(run_unsigned_cases, unsigned)

static void run_set_name_slot_cases(void) { run_name_cases(set_name_slot); }
static void run_set_name_slot_1008_cdca_cases(void) { run_name_cases(set_name_slot_1008_cdca); }
static void run_set_name_slot_1010_e658_cases(void) { run_name_cases(set_name_slot_1010_e658); }
static void run_set_name_slot_1018_b3f6_cases(void) { run_name_cases(set_name_slot_1018_b3f6); }
static void run_set_name_slot_1020_a94a_cases(void) { run_name_cases(set_name_slot_1020_a94a); }
static void run_set_name_slot_1028_e412_cases(void) { run_name_cases(set_name_slot_1028_e412); }
static void run_set_name_slot_1038_8775_cases(void) { run_name_cases(set_name_slot_1038_8775); }
static void run_set_name_slot_1048_de36_cases(void) { run_name_cases(set_name_slot_1048_de36); }
static void run_set_name_slot_1050_8e3a_cases(void) { run_name_cases(set_name_slot_1050_8e3a); }
static void run_set_name_slot_1058_c2a5_cases(void) { run_name_cases(set_name_slot_1058_c2a5); }
static void run_set_text_arg_cases(void) { run_int_cases(set_text_arg); }
static void run_set_text_arg_i_1008_cda6_cases(void) { run_int_cases(set_text_arg_i_1008_cda6); }
static void run_set_text_arg_i_1010_ebb0_cases(void) { run_int_cases(set_text_arg_i_1010_ebb0); }
static void run_set_text_arg_i_1018_b472_cases(void) { run_int_cases(set_text_arg_i_1018_b472); }
static void run_set_text_arg_i_1020_a926_cases(void) { run_int_cases(set_text_arg_i_1020_a926); }
static void run_set_text_arg_i_1028_e3ee_cases(void) { run_int_cases(set_text_arg_i_1028_e3ee); }
static void run_set_text_arg_i_1030_eb46_cases(void) { run_int_cases(set_text_arg_i_1030_eb46); }
static void run_set_text_arg_i_1038_86cc_cases(void) { run_int_cases(set_text_arg_i_1038_86cc); }
static void run_set_text_arg_i_1048_db6a_cases(void) { run_int_cases(set_text_arg_i_1048_db6a); }
static void run_set_text_arg_b_1008_ce52_cases(void) { run_byte_cases(set_text_arg_b_1008_ce52); }
static void run_set_text_arg_b_1030_eb6a_cases(void) { run_byte_cases(set_text_arg_b_1030_eb6a); }
static void run_set_text_arg_char_1020_a973_cases(void) { run_char_cases(set_text_arg_char_1020_a973); }
static void run_set_text_arg_char_1048_de8f_cases(void) { run_char_cases(set_text_arg_char_1048_de8f); }
static void run_set_text_arg_l_1020_aa27_cases(void) { run_long_cases(set_text_arg_l_1020_aa27); }
static void run_set_text_arg_l_1030_ec2f_cases(void) { run_long_cases(set_text_arg_l_1030_ec2f); }
static void run_set_text_arg_l_1048_db8e_cases(void) { run_long_cases(set_text_arg_l_1048_db8e); }
static void run_set_text_arg_u_1020_a9de_cases(void) { run_unsigned_cases(set_text_arg_u_1020_a9de); }
static void run_set_text_arg_u_1028_e3ca_cases(void) { run_unsigned_cases(set_text_arg_u_1028_e3ca); }
static void run_set_text_arg_u_1030_eafc_cases(void) { run_unsigned_cases(set_text_arg_u_1030_eafc); }

#define POPUP_POOL_BYTES 32
#define POPUP_BEYOND_COUNT_TEXT_BYTES 5

/* Before each case the name slots hold their pattern.
 * case: the slot (16-bit), the text pool's POPUP_POOL_BYTES bytes, the count of stored texts
 *       (16-bit), the POPUP_BEYOND_COUNT_TEXT_BYTES bytes of the text for a number past the
 *       count, the number of the text (16-bit)
 * answer: every byte of the name slots */
static void run_popup_say_cases(void)
{
    static char pool[POPUP_POOL_BYTES];
    i16 slot;
    i16 count;
    i16 text_number;

    g_text_pool.ptr = pool;
    while (read_exactly(&slot, sizeof slot) && read_exactly(pool, sizeof pool)
           && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, POPUP_BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(&text_number, sizeof text_number)) {
        g_text_count = count;
        fill_with_pattern(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES,
                          NAME_SLOTS_PATTERN_SALT);
        popup_say(slot, text_number);
        write_exactly(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES);
    }
}

const struct oracle_runner message_arguments_runners[] = {
    { "popup_say", run_popup_say_cases },
    { "set_name_slot", run_set_name_slot_cases },
    { "set_name_slot_1008_cdca", run_set_name_slot_1008_cdca_cases },
    { "set_name_slot_1010_e658", run_set_name_slot_1010_e658_cases },
    { "set_name_slot_1018_b3f6", run_set_name_slot_1018_b3f6_cases },
    { "set_name_slot_1020_a94a", run_set_name_slot_1020_a94a_cases },
    { "set_name_slot_1028_e412", run_set_name_slot_1028_e412_cases },
    { "set_name_slot_1038_8775", run_set_name_slot_1038_8775_cases },
    { "set_name_slot_1048_de36", run_set_name_slot_1048_de36_cases },
    { "set_name_slot_1050_8e3a", run_set_name_slot_1050_8e3a_cases },
    { "set_name_slot_1058_c2a5", run_set_name_slot_1058_c2a5_cases },
    { "set_text_arg", run_set_text_arg_cases },
    { "set_text_arg_i_1008_cda6", run_set_text_arg_i_1008_cda6_cases },
    { "set_text_arg_i_1010_ebb0", run_set_text_arg_i_1010_ebb0_cases },
    { "set_text_arg_i_1018_b472", run_set_text_arg_i_1018_b472_cases },
    { "set_text_arg_i_1020_a926", run_set_text_arg_i_1020_a926_cases },
    { "set_text_arg_i_1028_e3ee", run_set_text_arg_i_1028_e3ee_cases },
    { "set_text_arg_i_1030_eb46", run_set_text_arg_i_1030_eb46_cases },
    { "set_text_arg_i_1038_86cc", run_set_text_arg_i_1038_86cc_cases },
    { "set_text_arg_i_1048_db6a", run_set_text_arg_i_1048_db6a_cases },
    { "set_text_arg_b_1008_ce52", run_set_text_arg_b_1008_ce52_cases },
    { "set_text_arg_b_1030_eb6a", run_set_text_arg_b_1030_eb6a_cases },
    { "set_text_arg_char_1020_a973", run_set_text_arg_char_1020_a973_cases },
    { "set_text_arg_char_1048_de8f", run_set_text_arg_char_1048_de8f_cases },
    { "set_text_arg_l_1020_aa27", run_set_text_arg_l_1020_aa27_cases },
    { "set_text_arg_l_1030_ec2f", run_set_text_arg_l_1030_ec2f_cases },
    { "set_text_arg_l_1048_db8e", run_set_text_arg_l_1048_db8e_cases },
    { "set_text_arg_u_1020_a9de", run_set_text_arg_u_1020_a9de_cases },
    { "set_text_arg_u_1028_e3ca", run_set_text_arg_u_1028_e3ca_cases },
    { "set_text_arg_u_1030_eafc", run_set_text_arg_u_1030_eafc_cases },
};
const unsigned message_arguments_runner_count =
    sizeof message_arguments_runners / sizeof message_arguments_runners[0];
