/* power_plans.c -- oracle runners for what a European power's computer player judges of the
 * other powers and of founding colonies.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define POWERS 4
#define REGIONS 16

__attribute__((weak)) int g_rank_ids[POWERS];
__attribute__((weak)) unsigned char g_pop_by_nation[POWERS];
__attribute__((weak)) unsigned char g_nation_population[POWERS];
__attribute__((weak)) unsigned char g_nation_colony_count[POWERS];
__attribute__((weak)) unsigned char g_nation_cargo_capacity[POWERS];
__attribute__((weak)) signed char g_colonies_with_room[POWERS];
__attribute__((weak)) u16 g_military_power[POWERS];
__attribute__((weak)) i16 g_avg_colony_size[POWERS];
__attribute__((weak)) LeaderFace g_leader_traits[POWERS];
__attribute__((weak)) unsigned char g_region_colony_count[POWERS][REGIONS];
__attribute__((weak)) unsigned char g_region_unit_count[POWERS][REGIONS];
__attribute__((weak)) unsigned char g_region_attack[POWERS][REGIONS];

/* case: the nation and the other nation the routine is given, the player's nation, the
 *   count of turns, the count of colonies on the map and the strongest power (16-bit
 *   each); for each power its colonists in colonies, its colonists, its colonies, its
 *   ships' holds (one byte each) and its colonies with room (one signed byte); each
 *   power's military power and average colony size (16-bit each); each leader's four
 *   bytes; each power's flags; each power's treaty with each of the four; for each power
 *   its colonies, its units and its attack on each body of land (one byte each)
 * answer: the routine's result (16-bit) */
struct power_case {
    i16 nation;
    i16 other_nation;
    i16 player_nation;
    i16 turn_counter;
    i16 colony_count;
    i16 strongest_nation;
    unsigned char colony_populations[POWERS];
    unsigned char populations[POWERS];
    unsigned char colony_counts[POWERS];
    unsigned char cargo_capacities[POWERS];
    signed char colonies_with_room[POWERS];
    u16 military_powers[POWERS];
    i16 average_colony_sizes[POWERS];
    unsigned char leader_traits[POWERS][sizeof(LeaderFace)];
    unsigned char flags[POWERS];
    unsigned char treaties[POWERS][POWERS];
    unsigned char region_colonies[POWERS][REGIONS];
    unsigned char region_units[POWERS][REGIONS];
    unsigned char region_attacks[POWERS][REGIONS];
} __attribute__((packed));

static struct power_case given;

static int read_power_case(void)
{
    int power;

    if (!read_exactly(&given, sizeof given))
        return 0;
    g_game.player_nation = given.player_nation;
    g_game.turn_counter = given.turn_counter;
    g_game.colony_count = given.colony_count;
    g_rank_ids[POWERS - 1] = given.strongest_nation;
    __builtin_memcpy(g_pop_by_nation, given.colony_populations, POWERS);
    __builtin_memcpy(g_nation_population, given.populations, POWERS);
    __builtin_memcpy(g_nation_colony_count, given.colony_counts, POWERS);
    __builtin_memcpy(g_nation_cargo_capacity, given.cargo_capacities, POWERS);
    __builtin_memcpy(g_colonies_with_room, given.colonies_with_room, POWERS);
    __builtin_memcpy(g_military_power, given.military_powers, sizeof given.military_powers);
    __builtin_memcpy(g_avg_colony_size, given.average_colony_sizes,
                     sizeof given.average_colony_sizes);
    __builtin_memcpy(g_leader_traits, given.leader_traits, sizeof given.leader_traits);
    __builtin_memcpy(g_region_colony_count, given.region_colonies, sizeof given.region_colonies);
    __builtin_memcpy(g_region_unit_count, given.region_units, sizeof given.region_units);
    __builtin_memcpy(g_region_attack, given.region_attacks, sizeof given.region_attacks);
    for (power = 0; power < POWERS; power++) {
        g_nations[power].flags = given.flags[power];
        __builtin_memcpy(g_nations[power].rel, given.treaties[power], POWERS);
    }
    return 1;
}

static void run_is_enemy_cases(void)
{
    while (read_power_case())
        write_i16(is_enemy(given.nation, given.other_nation));
}

static void run_build_another_colony_cases(void)
{
    while (read_power_case())
        write_i16(build_another_colony(given.nation));
}

const struct oracle_runner power_plans_runners[] = {
    { "is_enemy", run_is_enemy_cases },
    { "build_another_colony", run_build_another_colony_cases },
};
const unsigned power_plans_runner_count =
    sizeof power_plans_runners / sizeof power_plans_runners[0];
