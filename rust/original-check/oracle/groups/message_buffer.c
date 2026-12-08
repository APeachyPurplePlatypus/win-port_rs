/* message_buffer.c -- oracle runners for the routines that build the message in its one
 * long buffer.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define MESSAGE_BUFFER_BYTES 2048
#define NUMBER_BUFFER_BYTES 32
#define ADDED_TEXT_BYTES 16

/* Stand-ins for what these routines take from the 1995 runtime library; its number to text
 * is the one the text group brings. */
__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *end = destination;

    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) char *STRCAT(char *destination, char *source)
{
    char *end = destination;

    while (*end != 0)
        end++;
    STRCPY(end, source);
    return destination;
}

/* case: one byte
 * answer: where the routine's result points, counted from the start of the message buffer
 *         (16-bit) */
static void run_buffer_cases(char *(*message_buffer)(void))
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker))
        write_i16((int)(message_buffer() - g_message_buf));
}

/* case: the message buffer's MESSAGE_BUFFER_BYTES bytes
 * answer: the buffer's bytes afterwards */
static void run_message_buf_clear_cases(void)
{
    while (read_exactly(g_message_buf, MESSAGE_BUFFER_BYTES)) {
        message_buf_clear();
        write_exactly(g_message_buf, MESSAGE_BUFFER_BYTES);
    }
}

/* case: the message buffer's MESSAGE_BUFFER_BYTES bytes, the text's ADDED_TEXT_BYTES bytes
 * answer: the buffer's bytes afterwards */
static void run_text_cases(void (*change_message)(char *))
{
    char text[ADDED_TEXT_BYTES];

    while (read_exactly(g_message_buf, MESSAGE_BUFFER_BYTES) && read_exactly(text, sizeof text)) {
        change_message(text);
        write_exactly(g_message_buf, MESSAGE_BUFFER_BYTES);
    }
}

/* case: the message buffer's MESSAGE_BUFFER_BYTES bytes, the number buffer's
 *       NUMBER_BUFFER_BYTES bytes, the number (16-bit)
 * answer: the message buffer's bytes afterwards, the number buffer's bytes afterwards */
static void run_number_cases(void (*say_number)(int))
{
    i16 number;

    while (read_exactly(g_message_buf, MESSAGE_BUFFER_BYTES)
           && read_exactly(g_number_buf, NUMBER_BUFFER_BYTES)
           && read_exactly(&number, sizeof number)) {
        say_number(number);
        write_exactly(g_message_buf, MESSAGE_BUFFER_BYTES);
        write_exactly(g_number_buf, NUMBER_BUFFER_BYTES);
    }
}

static void run_message_buf_1030_e99a_cases(void) { run_buffer_cases(message_buf_1030_e99a); }
static void run_message_buf_1058_bec6_cases(void) { run_buffer_cases(message_buf_1058_bec6); }
static void run_message_buf_1060_686e_cases(void) { run_buffer_cases(message_buf_1060_686e); }
static void run_message_buf_1060_899e_cases(void) { run_buffer_cases(message_buf_1060_899e); }
static void run_message_buf_cat_1058_c084_cases(void) { run_text_cases(message_buf_cat_1058_c084); }
static void run_message_buf_cat_1060_684c_cases(void) { run_text_cases(message_buf_cat_1060_684c); }
static void run_message_buf_cat_1060_897c_cases(void) { run_text_cases(message_buf_cat_1060_897c); }
static void run_message_buf_set_1030_e978_cases(void) { run_text_cases(message_buf_set_1030_e978); }
static void run_message_buf_set_1058_c0a6_cases(void) { run_text_cases(message_buf_set_1058_c0a6); }
static void run_message_buf_set_1060_682a_cases(void) { run_text_cases(message_buf_set_1060_682a); }
static void run_message_buf_set_1060_8925_cases(void) { run_text_cases(message_buf_set_1060_8925); }
static void run_say_number_1058_bede_cases(void) { run_number_cases(say_number_1058_bede); }
static void run_say_number_1060_8947_cases(void) { run_number_cases(say_number_1060_8947); }

const struct oracle_runner message_buffer_runners[] = {
    { "message_buf_1030_e99a", run_message_buf_1030_e99a_cases },
    { "message_buf_1058_bec6", run_message_buf_1058_bec6_cases },
    { "message_buf_1060_686e", run_message_buf_1060_686e_cases },
    { "message_buf_1060_899e", run_message_buf_1060_899e_cases },
    { "message_buf_clear", run_message_buf_clear_cases },
    { "message_buf_cat_1058_c084", run_message_buf_cat_1058_c084_cases },
    { "message_buf_cat_1060_684c", run_message_buf_cat_1060_684c_cases },
    { "message_buf_cat_1060_897c", run_message_buf_cat_1060_897c_cases },
    { "message_buf_set_1030_e978", run_message_buf_set_1030_e978_cases },
    { "message_buf_set_1058_c0a6", run_message_buf_set_1058_c0a6_cases },
    { "message_buf_set_1060_682a", run_message_buf_set_1060_682a_cases },
    { "message_buf_set_1060_8925", run_message_buf_set_1060_8925_cases },
    { "say_number_1058_bede", run_say_number_1058_bede_cases },
    { "say_number_1060_8947", run_say_number_1060_8947_cases },
};
const unsigned message_buffer_runner_count =
    sizeof message_buffer_runners / sizeof message_buffer_runners[0];
