/* text_edit.c -- oracle runners for the routines that read a number out of a text and tidy a
 * text in place.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

extern int btoi(char *text);
extern int xtoi(char *text);
extern int stoi(char *text);

#define TEXT_BYTES 16
#define PLAIN_CHARACTER_COUNT 128
#define CLASS_DIGIT 2
#define NO_NEWLINE (-1)

/* Stand-ins for what these routines take from the 1995 runtime library. They cover the
 * characters 0 to 127 only, which is all the cases hold. */
__attribute__((weak)) unsigned char _ctype[257];

static void mark_digits_in_class_table(void)
{
    int digit;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] = CLASS_DIGIT;
}

__attribute__((weak)) int toupper_rtl(int character)
{
    if (character >= 'a' && character <= 'z')
        return character - 'a' + 'A';
    return character;
}

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    unsigned length = 0;

    while (text[length] != 0)
        length++;
    return length;
}

__attribute__((weak)) char *strrchr_rtl(const char *text, int wanted)
{
    const char *last = 0;

    for (; *text != 0; text++)
        if (*text == (char)wanted)
            last = text;
    return (char *)last;
}

__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *end = destination;

    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) void *memcpy_rtl(void *destination, void *source, unsigned count)
{
    char *to = destination;
    char *from = source;

    while (count-- != 0)
        *to++ = *from++;
    return destination;
}

/* The library's text to number, as its documentation has it: blanks, an optional sign,
 * decimal digits. The cases hold no number past 32 bits. */
__attribute__((weak)) long ATOL(void *text)
{
    const char *character = text;
    int is_negative;
    long number = 0;

    while ((*character >= '\t' && *character <= '\r') || *character == ' ')
        character++;
    is_negative = *character == '-';
    if (*character == '-' || *character == '+')
        character++;
    for (; *character >= '0' && *character <= '9'; character++)
        number = number * 10 + (is_negative ? -(*character - '0') : *character - '0');
    return number;
}

/* case: the text's TEXT_BYTES bytes
 * answer: the number read, its low 16 bits */
static void run_number_cases(int (*read_number)(char *))
{
    char text[TEXT_BYTES];

    mark_digits_in_class_table();
    while (read_exactly(text, sizeof text))
        write_i16(read_number(text));
}

static void run_btoi_cases(void) { run_number_cases(btoi); }
static void run_xtoi_cases(void) { run_number_cases(xtoi); }

static int atol_1050_8de2_of(char *text) { return ATOL_1050_8de2(text); }
static void run_stoi_cases(void) { run_number_cases(stoi); }
static void run_atol_1050_8de2_cases(void) { run_number_cases(atol_1050_8de2_of); }

/* case: the text's TEXT_BYTES bytes
 * answer: the number read (32-bit) */
static void run_long_number_cases(long (*read_number)(void *))
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        long number = read_number(text);

        write_exactly(&number, sizeof number);
    }
}

static void run_atol_1008_d87e_cases(void) { run_long_number_cases(ATOL_1008_d87e); }
static void run_atol_1028_e4e9_cases(void) { run_long_number_cases(ATOL_1028_e4e9); }
static void run_atol_1040_a82d_cases(void) { run_long_number_cases(ATOL_1040_a82d); }

/* case: the text's TEXT_BYTES bytes
 * answer: the bytes afterwards */
static void run_trim_right_cases(void)
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        trim_right(text);
        write_exactly(text, sizeof text);
    }
}

/* case: the text's TEXT_BYTES bytes, the character to take out
 * answer: the bytes afterwards */
static void run_strip_char_cases(void)
{
    char text[TEXT_BYTES];
    char unwanted;

    while (read_exactly(text, sizeof text) && read_exactly(&unwanted, sizeof unwanted)) {
        strip_char(text, unwanted);
        write_exactly(text, sizeof text);
    }
}

/* case: the text's TEXT_BYTES bytes
 * answer: the bytes afterwards, then where the text was cut or NO_NEWLINE (16-bit) */
static void run_cut_at_newline_cases(void)
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        char *cut = cut_at_newline(text);

        write_exactly(text, sizeof text);
        write_i16(cut == 0 ? NO_NEWLINE : (int)(cut - text));
    }
}

/* case: the text's TEXT_BYTES bytes, the first being its length
 * answer: the bytes afterwards */
static void run_pascal_to_c_cases(void)
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        pascal_to_c(text);
        write_exactly(text, sizeof text);
    }
}

/* case: the two characters
 * answer: one byte, 0 when the first is chosen and 1 when the second is */
static void run_max_char_ptr_cases(void)
{
    char characters[2];

    while (read_exactly(characters, sizeof characters)) {
        unsigned char chosen =
            (unsigned char)(max_char_ptr(&characters[0], &characters[1]) - characters);

        write_exactly(&chosen, sizeof chosen);
    }
}

/* case: a character as a 16-bit number
 * answer: the routine's result (16-bit) */
static void run_to_upper_cases(void)
{
    i16 character;

    while (read_exactly(&character, sizeof character))
        write_i16(to_upper(character));
}

/* case: a character
 * answer: the routine's result, one byte */
static void run_to_upper_char_cases(void)
{
    unsigned char character;

    while (read_exactly(&character, sizeof character)) {
        unsigned char capital = to_upper_char(character);

        write_exactly(&capital, sizeof capital);
    }
}

/* case: the text's TEXT_BYTES bytes
 * answer: the bytes afterwards */
static void run_to_pascal_string_cases(void)
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        to_pascal_string(text);
        write_exactly(text, sizeof text);
    }
}

/* case: the text's TEXT_BYTES bytes
 * answer: the bytes afterwards */
static void run_fileio_purge_all_spaces_cases(void)
{
    char text[TEXT_BYTES];

    while (read_exactly(text, sizeof text)) {
        fileio_purge_all_spaces(text);
        write_exactly(text, sizeof text);
    }
}

const struct oracle_runner text_edit_runners[] = {
    { "to_upper", run_to_upper_cases },
    { "to_upper_char", run_to_upper_char_cases },
    { "to_pascal_string", run_to_pascal_string_cases },
    { "fileio_purge_all_spaces", run_fileio_purge_all_spaces_cases },
    { "btoi", run_btoi_cases },
    { "xtoi", run_xtoi_cases },
    { "stoi", run_stoi_cases },
    { "ATOL_1008_d87e", run_atol_1008_d87e_cases },
    { "ATOL_1028_e4e9", run_atol_1028_e4e9_cases },
    { "ATOL_1040_a82d", run_atol_1040_a82d_cases },
    { "ATOL_1050_8de2", run_atol_1050_8de2_cases },
    { "trim_right", run_trim_right_cases },
    { "strip_char", run_strip_char_cases },
    { "cut_at_newline", run_cut_at_newline_cases },
    { "pascal_to_c", run_pascal_to_c_cases },
    { "max_char_ptr", run_max_char_ptr_cases },
};
const unsigned text_edit_runner_count = sizeof text_edit_runners / sizeof text_edit_runners[0];
