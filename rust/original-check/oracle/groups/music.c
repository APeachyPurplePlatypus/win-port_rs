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

__attribute__((weak)) int g_cd_is_game_disc;

/* case: the note of the game's disc beforehand (16-bit)
 * answer: the note after LoadTray, then what soundQueue gives for the note as it was
 *         beforehand and as it is afterwards (16-bit each) */
static void run_game_disc_cases(void)
{
    i16 note;
    int given_beforehand;

    while (read_exactly(&note, sizeof note)) {
        g_cd_is_game_disc = note;
        given_beforehand = soundQueue();
        LoadTray();
        write_i16(g_cd_is_game_disc);
        write_i16(given_beforehand);
        write_i16(soundQueue());
    }
}

__attribute__((weak)) int g_cd_wrong_disc;

static i16 disc_tracks;
static i16 tracks_played;
static i16 last_track_played;

#define MOST_PLAYER_CALLS 6
#define SOUND_NAME_BYTES 16

enum player_call { NO_CALL, CLOSE_CD, COUNT_TRACKS, PLAY_TRACK, PLAY_SOUND, WATCH_TRACK_END };

/* What the game asked of the players of the disc and of sounds, in order. */
static struct player_call_note {
    unsigned char call;
    i16 track;
    char sound_name[SOUND_NAME_BYTES];
} __attribute__((packed)) player_calls[MOST_PLAYER_CALLS];
static i16 player_calls_made;

static struct player_call_note *note_player_call(enum player_call call)
{
    static struct player_call_note unkept;
    struct player_call_note *note =
        player_calls_made < MOST_PLAYER_CALLS ? &player_calls[player_calls_made] : &unkept;

    player_calls_made++;
    note->call = call;
    return note;
}

static long play_track_answer = 1;

__attribute__((weak)) int MSGetCDTracks(void)
{
    note_player_call(COUNT_TRACKS);
    return disc_tracks;
}

__attribute__((weak)) long MSPlayCDTrack(unsigned char track)
{
    tracks_played++;
    last_track_played = track;
    note_player_call(PLAY_TRACK)->track = track;
    return play_track_answer;
}

__attribute__((weak)) void MSCloseCD(void)
{
    note_player_call(CLOSE_CD);
}

__attribute__((weak)) void PlaySnd(void *name)
{
    struct player_call_note *note = note_player_call(PLAY_SOUND);
    const char *letters = name;
    int position;

    for (position = 0; position < SOUND_NAME_BYTES - 1 && letters[position]; position++)
        note->sound_name[position] = letters[position];
}

extern void LoadTray(void);

/* The player is given a routine to call when a track ends: noted, with whether the routine
 * is LoadTray as the track of the note. */
__attribute__((weak)) void SetCDCallback(void *routine)
{
    note_player_call(WATCH_TRACK_END)->track = routine == (void *)LoadTray;
}

/* case:   the tracks the player counts, the note of the game's disc and the note of
 *         another disc beforehand (16-bit each)
 * answer: the two notes afterwards and how many calls were made on the players (16-bit
 *         each); the calls */
static void run_sound_init_cases(void)
{
    struct {
        i16 tracks;
        i16 game_disc;
        i16 other_disc;
    } __attribute__((packed)) init_given;

    while (read_exactly(&init_given, sizeof init_given)) {
        disc_tracks = init_given.tracks;
        g_cd_is_game_disc = init_given.game_disc;
        g_cd_wrong_disc = init_given.other_disc;
        __builtin_memset(player_calls, 0, sizeof player_calls);
        player_calls_made = 0;
        sound_init();
        write_i16(g_cd_is_game_disc);
        write_i16(g_cd_wrong_disc);
        write_i16(player_calls_made);
        write_exactly(player_calls, sizeof player_calls);
    }
}

/* case:   one byte that is not read
 * answer: how many calls were made on the players (16-bit); the calls */
static void run_DoFireworks_cases(void)
{
    char unread;

    while (read_exactly(&unread, 1)) {
        __builtin_memset(player_calls, 0, sizeof player_calls);
        player_calls_made = 0;
        DoFireworks();
        write_i16(player_calls_made);
        write_exactly(player_calls, sizeof player_calls);
    }
}

extern void PlayRandomTrack(void);

/* case:   generator state (32-bit); the tracks the player counts, the note of the game's
 *         disc and the note of another disc beforehand (16-bit each)
 * answer: the two notes afterwards, how many tracks were played and the last of them
 *         (16-bit each), generator state afterwards (32-bit) */
static void run_PlayRandomTrack_cases(void)
{
    struct {
        u32 state;
        i16 tracks;
        i16 game_disc;
        i16 other_disc;
    } __attribute__((packed)) track_given;

    while (read_exactly(&track_given, sizeof track_given)) {
        generator_state = track_given.state;
        disc_tracks = track_given.tracks;
        g_cd_is_game_disc = track_given.game_disc;
        g_cd_wrong_disc = track_given.other_disc;
        play_track_answer = 1;
        tracks_played = 0;
        last_track_played = 0;
        PlayRandomTrack();
        write_i16(g_cd_is_game_disc);
        write_i16(g_cd_wrong_disc);
        write_i16(tracks_played);
        write_i16(last_track_played);
        write_generator_state();
    }
}

__attribute__((weak)) int g_sound_music;
__attribute__((weak)) int g_sound_event_music;
__attribute__((weak)) int g_sound_effects;

extern void sound_play(unsigned id);

/* case:   generator state (32-bit); what the player answers when asked to play a track
 *         (32-bit); the sound's number, whether tunes, the music of events and sounds are
 *         played, the note of the game's disc and of another disc beforehand, and the
 *         tracks the player counts (16-bit each)
 * answer: the two notes afterwards and how many calls the players were given (16-bit
 *         each), the first MOST_PLAYER_CALLS of the calls, generator state afterwards
 *         (32-bit) */
static void run_sound_play_cases(void)
{
    struct {
        u32 state;
        i32 play_answer;
        u16 number;
        i16 music;
        i16 event_music;
        i16 effects;
        i16 game_disc;
        i16 other_disc;
        i16 tracks;
    } __attribute__((packed)) sound_given;

    while (read_exactly(&sound_given, sizeof sound_given)) {
        generator_state = sound_given.state;
        play_track_answer = sound_given.play_answer;
        g_sound_music = sound_given.music;
        g_sound_event_music = sound_given.event_music;
        g_sound_effects = sound_given.effects;
        g_cd_is_game_disc = sound_given.game_disc;
        g_cd_wrong_disc = sound_given.other_disc;
        disc_tracks = sound_given.tracks;
        __builtin_memset(player_calls, 0, sizeof player_calls);
        player_calls_made = 0;
        sound_play(sound_given.number);
        write_i16(g_cd_is_game_disc);
        write_i16(g_cd_wrong_disc);
        write_i16(player_calls_made);
        write_exactly(player_calls, sizeof player_calls);
        write_generator_state();
    }
}

__attribute__((weak)) int g_music_change;
__attribute__((weak)) int g_pending_track;
__attribute__((weak)) int g_cur_track;
__attribute__((weak)) int g_prev_group;
__attribute__((weak)) char g_debug_mode;

extern void check_music(void);

/* case:   generator state and the tick count the clock reports (32-bit each); the game's
 *         flags, whether tunes are played, whether a change of tune was asked for, the
 *         note of the game's disc and of another disc, the tracks the player counts, the
 *         tune asked for, the tune playing, the mood, the mood to come, whether the game
 *         is being tried out, whether the music of events is played, the mood before,
 *         and the number the routine is given, where it takes one (16-bit each)
 * answer: whether a change is still asked for, the two notes, the tune asked for, the
 *         tune playing, the mood, the mood to come and the mood before (16-bit each); how
 *         many calls the players were given (16-bit) and the first MOST_PLAYER_CALLS of
 *         them; generator state afterwards (32-bit) */
static void run_music_cases(void (*routine)(int))
{
    struct {
        u32 state;
        i32 ticks;
        i16 flags;
        i16 music;
        i16 change;
        i16 game_disc;
        i16 other_disc;
        i16 tracks;
        i16 pending;
        i16 playing;
        i16 mood;
        i16 next_mood;
        i16 debug;
        i16 event_music;
        i16 mood_before;
        i16 argument;
    } __attribute__((packed)) music_given;

    while (read_exactly(&music_given, sizeof music_given)) {
        generator_state = music_given.state;
        ticks_to_report = music_given.ticks;
        g_game.game_flags = music_given.flags;
        g_sound_music = music_given.music;
        g_sound_event_music = music_given.event_music;
        g_sound_effects = 1;
        g_music_change = music_given.change;
        g_cd_is_game_disc = music_given.game_disc;
        g_cd_wrong_disc = music_given.other_disc;
        disc_tracks = music_given.tracks;
        g_pending_track = music_given.pending;
        g_cur_track = music_given.playing;
        g_mood = music_given.mood;
        g_next_mood = music_given.next_mood;
        g_prev_group = music_given.mood_before;
        g_debug_mode = (char)music_given.debug;
        play_track_answer = 1;
        __builtin_memset(player_calls, 0, sizeof player_calls);
        player_calls_made = 0;
        routine(music_given.argument);
        write_i16(g_music_change);
        write_i16(g_cd_is_game_disc);
        write_i16(g_cd_wrong_disc);
        write_i16(g_pending_track);
        write_i16(g_cur_track);
        write_i16(g_mood);
        write_i16(g_next_mood);
        write_i16(g_prev_group);
        write_i16(player_calls_made);
        write_exactly(player_calls, sizeof player_calls);
        write_generator_state();
    }
}

extern void force_mood(int mood);
extern void force_music(int track);

static void check_music_without_a_number(int unused) { check_music(); }

static void run_check_music_cases(void) { run_music_cases(check_music_without_a_number); }
extern void new_mood(int mood);
static void run_new_mood_cases(void) { run_music_cases(new_mood); }
static void run_force_mood_cases(void) { run_music_cases(force_mood); }
static void run_force_music_cases(void) { run_music_cases(force_music); }

const struct oracle_runner music_runners[] = {
    { "force_mood", run_force_mood_cases },
    { "sound_init", run_sound_init_cases },
    { "DoFireworks", run_DoFireworks_cases },
    { "new_mood", run_new_mood_cases },
    { "force_music", run_force_music_cases },
    { "check_music", run_check_music_cases },
    { "sound_play", run_sound_play_cases },
    { "PlayRandomTrack", run_PlayRandomTrack_cases },
    { "music_set_next_group", run_music_set_next_group_cases },
    { "music_by_number", run_music_by_number_cases },
    { "set_mood", run_set_mood_cases },
    { "LoadTray", run_game_disc_cases },
    { "soundQueue", run_game_disc_cases },
};
const unsigned music_runner_count = sizeof music_runners / sizeof music_runners[0];
