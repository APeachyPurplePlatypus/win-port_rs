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

const struct oracle_runner music_runners[] = {
    { "set_mood", run_set_mood_cases },
};
const unsigned music_runner_count = sizeof music_runners / sizeof music_runners[0];
