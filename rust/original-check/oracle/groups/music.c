/* music.c -- oracle runners for the routines that choose what music plays.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* case: the mood the game holds beforehand, the mood to set (16-bit each)
 * answer: the mood the game holds afterwards (16-bit) */
static void run_set_mood_cases(void)
{
    i16 moods[2];

    while (read_exactly(moods, sizeof moods)) {
        g_mood = moods[0];
        set_mood(moods[1]);
        write_i16(g_mood);
    }
}

/* case: the next group the game holds beforehand, the group to name (16-bit each)
 * answer: the next group the game holds afterwards (16-bit) */
static void run_music_set_next_group_cases(void)
{
    i16 groups[2];

    while (read_exactly(groups, sizeof groups)) {
        g_next_mood = groups[0];
        music_set_next_group(groups[1]);
        write_i16(g_next_mood);
    }
}

/* case: a number on the music menu (16-bit)
 * answer: the tune (16-bit) */
static void run_music_by_number_cases(void)
{
    i16 number;

    while (read_exactly(&number, sizeof number))
        write_i16(music_by_number(number));
}

const struct oracle_runner music_runners[] = {
    { "music_set_next_group", run_music_set_next_group_cases },
    { "music_by_number", run_music_by_number_cases },
    { "set_mood", run_set_mood_cases },
};
const unsigned music_runner_count = sizeof music_runners / sizeof music_runners[0];
