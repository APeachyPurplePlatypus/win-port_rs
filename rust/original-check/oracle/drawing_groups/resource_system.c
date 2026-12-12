/* resource_system.c -- oracle runners for finding, loading and releasing the game's
 * resources, and for opening and closing libraries of them.
 *
 * The system calls are stand-ins over a small fixed set of modules: the program (handle
 * 0x100) and three libraries the game can open by name. Each has resources of a kind with a
 * number or a name; kinds and names compare without regard to case, as Windows' did. A
 * library is given the next handle from 1 each time it is opened. A loaded resource's
 * handle is its module times 256 plus its place plus one. See oracle_support.h.
 */
#include "oracle_support.h"

#define MODULE_COUNT 4
#define RESOURCES_PER_MODULE 6
#define NAME_BYTES 12
#define STEPS 12
#define SHOWN_BYTES 8
#define PROGRAM 0x100

struct stand_in_resource {
    const char *kind;
    int number;
    const char *name;
    const char *contents;
};

/* Module 0 is the program; 1 to 3 the libraries, opened by the names below. */
static const struct stand_in_resource modules[MODULE_COUNT][RESOURCES_PER_MODULE] = {
    { { "SPRT", 1, 0, "program sprite one" }, { "TEXT", 0, "ABANDON", "program text" },
      { "CVPC", 7, 0, "program picture" } },
    { { "SPRT", 1, 0, "first library sprite one" }, { "SPRT", 2, 0, "first library sprite two" },
      { "TEXT", 0, "NEW_WORLD", "first library new world" }, { "TEXT", 0, "KING_S_MEN", "the king's men" } },
    { { "SPRT", 2, 0, "second library two" }, { "SPRT", 3, 0, "second library three" },
      { "TEXT", 0, "ABANDON", "second abandon" }, { "SPRT", -2, 0, "minus two" } },
    { { "SPRT", 3, 0, "third library three" }, { "SPRT", 4, 0, "third library four" },
      { "CVPC", 7, 0, "third picture" } },
};
static const char *const library_names[MODULE_COUNT] = { 0, "LIBA.DLL", "LIBB.DLL", "LIBC.DLL" };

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

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    unsigned length = 0;

    while (text[length] != 0)
        length++;
    return length;
}

/* The shipped stub_reporter is an empty routine; its file names it report_error. */
__attribute__((weak)) void stub_reporter(void *ctx, char *message)
{
    (void)ctx;
    (void)message;
}

static unsigned module_of_handle[64];
static unsigned handles_given;
static unsigned resources_freed;

static int same_letters(const char *a, const char *b)
{
    for (;; a++, b++) {
        char x = *a >= 'a' && *a <= 'z' ? *a - 32 : *a;
        char y = *b >= 'a' && *b <= 'z' ? *b - 32 : *b;

        if (x != y)
            return 0;
        if (x == 0)
            return 1;
    }
}

__attribute__((weak)) unsigned LoadLibrary(const char *name)
{
    unsigned module;

    for (module = 1; module < MODULE_COUNT; module++)
        if (same_letters(name, library_names[module])) {
            module_of_handle[++handles_given] = module;
            return handles_given;
        }
    return 0;
}

__attribute__((weak)) void FreeLibrary(unsigned handle)
{
    (void)handle;
}

static unsigned module_of(unsigned handle)
{
    return handle == PROGRAM ? 0 : module_of_handle[handle];
}

__attribute__((weak)) unsigned FindResource(unsigned handle, const char *name, const char *kind)
{
    unsigned module = module_of(handle);
    int place;

    for (place = 0; place < RESOURCES_PER_MODULE; place++) {
        const struct stand_in_resource *r = &modules[module][place];

        if (r->kind == 0 || !same_letters(kind, r->kind))
            continue;
        if ((uintptr_t)name < 0x10000) {
            if (r->name == 0 && (unsigned)(uint16_t)r->number == (unsigned)(uintptr_t)name)
                return module * 256 + place + 1;
        } else if (r->name != 0 && same_letters(name, r->name))
            return module * 256 + place + 1;
    }
    return 0;
}

__attribute__((weak)) unsigned LoadResource(unsigned handle, unsigned found)
{
    (void)handle;
    return found;
}

static const char *contents_of(unsigned found)
{
    return modules[(found - 1) / 256][(found - 1) % 256].contents;
}

__attribute__((weak)) void *LockResource(int found)
{
    return (void *)contents_of(found);
}

__attribute__((weak)) int GlobalUnlock(unsigned h)
{
    (void)h;
    return 0;
}

__attribute__((weak)) int FreeResource(int found)
{
    (void)found;
    resources_freed++;
    return 0;
}

__attribute__((weak)) unsigned long GlobalSize(unsigned found)
{
    return __builtin_strlen(contents_of(found));
}

/* case: steps of 16 bytes each: what to do (16-bit), a number (16-bit), and twelve bytes of
 * a name. 0 opens the library named, 1 closes the library with the number for a handle, 2
 * finds the kind named numbered, 3 finds the kind SPRT or TEXT (number 0 or 1) by the name.
 * answer: after each step, the open libraries' handles (16-bit count then each); then for a
 * find, whether it was found, its size, its first eight bytes, the name as the system
 * looked it up, and whether releasing it gave it back */
static void run_resource_steps_cases(void)
{
    static const char *const kinds[2] = { "SPRT", "TEXT" };
    struct { i16 what, number; char name[NAME_BYTES]; } steps[STEPS];
    int step;
    unsigned i;

    while (read_exactly(steps, sizeof steps)) {
        handles_given = 0;
        g_hinstance = PROGRAM;
        g_resource_lib_count = 0;
        for (step = 0; step < STEPS; step++) {
            void *found = 0;
            char name[NAME_BYTES + 1];

            __builtin_memcpy(name, steps[step].name, NAME_BYTES);
            name[NAME_BYTES] = 0;
            switch (steps[step].what) {
            case 0: write_i16(MSOpenResFile(name)); break;
            case 1: close_resource_dll((uint16_t)steps[step].number); break;
            case 2: found = MSGetResource(name, steps[step].number); break;
            default: found = MSGetNamedResource((unsigned char *)kinds[steps[step].number & 1], (unsigned char *)name); break;
            }
            write_i16(g_resource_lib_count);
            for (i = 0; i < g_resource_lib_count; i++)
                write_i16(g_resource_libs[i]);
            if (steps[step].what >= 2) {
                unsigned freed = resources_freed;
                char shown[SHOWN_BYTES];

                write_i16(found != 0);
                __builtin_memset(shown, 0, sizeof shown);
                if (found != 0) {
                    const char *bytes = (const char *)MSLockResource(found);
                    long size = block_size(found);

                    write_exactly(&size, sizeof size);
                    __builtin_memcpy(shown, bytes, size < SHOWN_BYTES ? size : SHOWN_BYTES);
                    MSUnlockResource(found);
                    MSReleaseResource(found);
                } else {
                    long none = 0;

                    write_exactly(&none, sizeof none);
                }
                write_exactly(shown, sizeof shown);
                write_exactly(name, NAME_BYTES);
                write_i16(resources_freed - freed);
            }
        }
    }
}

const struct oracle_runner resource_system_runners[] = {
    { "MSGetResource", run_resource_steps_cases },
};
const unsigned resource_system_runner_count = sizeof resource_system_runners / sizeof resource_system_runners[0];
