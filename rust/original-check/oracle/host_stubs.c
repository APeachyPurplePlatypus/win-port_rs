/* host_stubs.c -- stand-ins for what the original routines call outside the game's rules. */
#include "oracle_support.h"

unsigned char messages_shown;
i16 last_message_argument;
long ticks_to_report;
/* The runtime library's generator, as src/host/borland_rtl.c has it. */
unsigned long generator_state;

void *memory_by_handle[MEMORY_HANDLE_COUNT];
unsigned char memory_locks_asked;

void *MSHLock(int handle)
{
    memory_locks_asked++;
    return handle != 0 ? memory_by_handle[handle] : 0;
}

int popm(char *text_key, int argument)
{
    (void)text_key;
    messages_shown++;
    last_message_argument = (i16)argument;
    return 0;
}

int rand_rtl(void)
{
    generator_state = (generator_state * 0x015A4E35UL + 1) & 0xffffffffUL;
    return (int)((generator_state >> 16) & 0x7FFF);
}

void srand_rtl(unsigned seed)
{
    generator_state = (unsigned short)seed;
}

long MSGetTicks_1040_aaa0(void)
{
    return ticks_to_report;
}

void write_generator_state(void)
{
    u32 state = (u32)generator_state;
    write_exactly(&state, sizeof state);
}
