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

const struct oracle_runner file_names_runners[] = {
    { "ensure_extension", run_ensure_extension_cases },
    { "set_file_extension", run_set_file_extension_cases },
    { "join_path", run_join_path_cases },
};
const unsigned file_names_runner_count =
    sizeof file_names_runners / sizeof file_names_runners[0];
