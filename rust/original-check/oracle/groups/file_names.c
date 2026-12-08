/* file_names.c -- oracle runners for the routines that put a file's name together.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define NAME_BYTES 24
#define PART_BYTES 8

/* Stand-ins for the routines of the 1995 runtime library these routines call. */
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

__attribute__((weak)) char *STRUPR(char *text)
{
    char *character;

    for (character = text; *character != 0; character++)
        if (*character >= 'a' && *character <= 'z')
            *character = (char)(*character - 'a' + 'A');
    return text;
}

__attribute__((weak)) char *strrchr_rtl(const char *text, int wanted)
{
    const char *last = 0;

    for (; *text != 0; text++)
        if (*text == (char)wanted)
            last = text;
    return (char *)last;
}

#define MOST_DIGITS 16

/* The library's number to text, as the C port's src/host/borland_rtl.c has it: the number is
 * taken as a 16-bit int. */
__attribute__((weak)) char *LTOA1(int value, char *buffer, int radix)
{
    char reversed_digits[MOST_DIGITS];
    int digit_count = 0;
    long as_sixteen_bits = radix == 10 ? (long)(short)value : (long)(unsigned short)value;
    int is_negative = radix == 10 && as_sixteen_bits < 0;
    unsigned long magnitude = (unsigned long)(is_negative ? -as_sixteen_bits : as_sixteen_bits);
    char *out = buffer;

    do {
        int digit = (int)(magnitude % (unsigned)radix);
        reversed_digits[digit_count++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
        magnitude /= (unsigned)radix;
    } while (magnitude != 0);
    if (is_negative)
        *out++ = '-';
    while (digit_count != 0)
        *out++ = reversed_digits[--digit_count];
    *out = 0;
    return buffer;
}

/* case: the name's NAME_BYTES bytes, the extension's PART_BYTES bytes
 * answer: the name's bytes afterwards */
static void run_ensure_extension_cases(void)
{
    char name[NAME_BYTES];
    char extension[PART_BYTES];

    while (read_exactly(name, sizeof name) && read_exactly(extension, sizeof extension)) {
        ensure_extension(name, extension);
        write_exactly(name, sizeof name);
    }
}

/* case: the destination's NAME_BYTES bytes, the source's NAME_BYTES bytes, the extension's
 *       PART_BYTES bytes, then one byte that is not zero when the destination is to be its
 *       own source
 * answer: the destination's bytes afterwards */
static void run_set_file_extension_cases(void)
{
    char destination[NAME_BYTES];
    char source[NAME_BYTES];
    char extension[PART_BYTES];
    unsigned char is_own_source;

    while (read_exactly(destination, sizeof destination) && read_exactly(source, sizeof source)
           && read_exactly(extension, sizeof extension)
           && read_exactly(&is_own_source, sizeof is_own_source)) {
        set_file_extension(destination, is_own_source ? destination : source, extension);
        write_exactly(destination, sizeof destination);
    }
}

/* case: the destination's NAME_BYTES bytes, the folder's PART_BYTES bytes, the file name's
 *       PART_BYTES bytes
 * answer: the destination's bytes afterwards, then one byte that is 1 when the routine
 *         returned the destination */
static void run_join_path_cases(void)
{
    char destination[NAME_BYTES];
    char folder[PART_BYTES];
    char file_name[PART_BYTES];

    while (read_exactly(destination, sizeof destination) && read_exactly(folder, sizeof folder)
           && read_exactly(file_name, sizeof file_name)) {
        unsigned char returned_destination = join_path(destination, folder, file_name) == destination;

        write_exactly(destination, sizeof destination);
        write_exactly(&returned_destination, sizeof returned_destination);
    }
}

/* case: the destination's NAME_BYTES bytes, one byte that says whether the data folder is
 *       used, the folder's PART_BYTES bytes, the file name's PART_BYTES bytes
 * answer: the destination's bytes afterwards, then one byte that is 1 when the routine
 *         returned the destination */
static void run_make_data_path_cases(void)
{
    char destination[NAME_BYTES];
    unsigned char is_folder_used;
    char file_name[PART_BYTES];

    while (read_exactly(destination, sizeof destination)
           && read_exactly(&is_folder_used, sizeof is_folder_used)
           && read_exactly(g_data_dir, PART_BYTES) && read_exactly(file_name, sizeof file_name)) {
        unsigned char returned_destination;

        g_use_data_dir = is_folder_used;
        returned_destination = make_data_path(destination, file_name) == destination;
        write_exactly(destination, sizeof destination);
        write_exactly(&returned_destination, sizeof returned_destination);
    }
}

/* case: the name's NAME_BYTES bytes, the value the routine never reads (16-bit)
 * answer: the name's bytes afterwards */
static void run_save_slot_file_name_cases(void)
{
    char name[NAME_BYTES];
    i16 unread;

    while (read_exactly(name, sizeof name) && read_exactly(&unread, sizeof unread)) {
        save_slot_file_name(name, unread);
        write_exactly(name, sizeof name);
    }
}

/* case: the name's NAME_BYTES bytes, the player's nation (16-bit), the year (16-bit)
 * answer: the name's bytes afterwards */
static void run_build_save_game_name_cases(void)
{
    char name[NAME_BYTES];
    i16 player_nation;
    i16 year;

    while (read_exactly(name, sizeof name) && read_exactly(&player_nation, sizeof player_nation)
           && read_exactly(&year, sizeof year)) {
        g_game.player_nation = player_nation;
        g_game.year = year;
        BuildSaveGameName(name);
        write_exactly(name, sizeof name);
    }
}

const struct oracle_runner file_names_runners[] = {
    { "ensure_extension", run_ensure_extension_cases },
    { "set_file_extension", run_set_file_extension_cases },
    { "join_path", run_join_path_cases },
    { "make_data_path", run_make_data_path_cases },
    { "save_slot_file_name", run_save_slot_file_name_cases },
    { "BuildSaveGameName", run_build_save_game_name_cases },
};
const unsigned file_names_runner_count =
    sizeof file_names_runners / sizeof file_names_runners[0];
