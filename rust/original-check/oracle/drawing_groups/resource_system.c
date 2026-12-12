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

/* The program's sprite and picture numbered 5000 hold a case's bytes: as many as a sprite
 * case carries, or as a picture case gives `use_case_picture`. */
#define CASE_PICTURE 5000
#define PICTURE_BYTES 256
#define CASE_PICTURE_CAPACITY 0x1000
static unsigned char case_picture[CASE_PICTURE_CAPACITY];
static unsigned case_picture_length;

/* Module 0 is the program; 1 to 3 the libraries, opened by the names below. */
static const struct stand_in_resource modules[MODULE_COUNT][RESOURCES_PER_MODULE] = {
    { { "SPRT", 1, 0, "program sprite one" }, { "TEXT", 0, "ABANDON", "program text" },
      { "CVPC", 7, 0, "program picture" }, { "SPRT", CASE_PICTURE, 0, "" }, { "CVPC", CASE_PICTURE, 0, "" } },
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

static void write_rect(const RECT *area)
{
    write_i16(area->left);
    write_i16(area->top);
    write_i16(area->right);
    write_i16(area->bottom);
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

static const struct stand_in_resource *resource_of(unsigned found)
{
    return &modules[(found - 1) / 256][(found - 1) % 256];
}

static const char *contents_of(unsigned found)
{
    const struct stand_in_resource *r = resource_of(found);

    return r->name == 0 && r->number == CASE_PICTURE ? (const char *)case_picture : r->contents;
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
    const struct stand_in_resource *r = resource_of(found);

    return r->name == 0 && r->number == CASE_PICTURE ? case_picture_length : __builtin_strlen(r->contents);
}

/* Memory the system lends: a few blocks, each found by its handle, its number plus one. */
#define BLOCK_COUNT 8
#define BLOCK_BYTES 0x6000
static unsigned char blocks[BLOCK_COUNT][BLOCK_BYTES];
static int block_lent[BLOCK_COUNT];
static unsigned blocks_freed;
/* How many bytes each block was asked for; other groups report it. */
unsigned long block_sizes_asked[BLOCK_COUNT];

__attribute__((weak)) unsigned GlobalAlloc(unsigned flags, unsigned long size)
{
    unsigned block;

    (void)flags;
    if (size > BLOCK_BYTES)
        return 0;
    for (block = 0; block < BLOCK_COUNT; block++)
        if (!block_lent[block]) {
            block_lent[block] = 1;
            block_sizes_asked[block] = size;
            __builtin_memset(blocks[block], 0, BLOCK_BYTES);
            return block + 1;
        }
    return 0;
}

__attribute__((weak)) void *GlobalLock(unsigned handle)
{
    return blocks[handle - 1];
}

__attribute__((weak)) unsigned GlobalFree(unsigned handle)
{
    block_lent[handle - 1] = 0;
    blocks_freed++;
    return 0;
}

/* Has the program's case picture hold `length` bytes; other groups' cases give them. */
void use_case_picture(const unsigned char *bytes, unsigned length)
{
    __builtin_memcpy(case_picture, bytes, length);
    case_picture_length = length;
}

/* How many resources were released; other groups report it. */
unsigned resources_freed_so_far(void)
{
    return resources_freed;
}

/* How many blocks are lent; other groups report it. */
unsigned blocks_lent(void)
{
    unsigned block, lent = 0;

    for (block = 0; block < BLOCK_COUNT; block++)
        lent += block_lent[block];
    return lent;
}

__attribute__((weak)) void hmemcpy(void *destination, void *source, long count)
{
    __builtin_memcpy(destination, source, count);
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

/* case: whether the sprite already holds memory (16-bit) and whether that memory is held,
 * the picture to load (16-bit), the picture's length (16-bit) and bytes
 * answer: the sprite's hot spot, bounds, area and key, whether it has a handle and holds its
 * memory, whether its earlier memory was given back, whether the resource was released, and
 * the bytes its memory holds */
static void run_sprite_init_cases(void)
{
    i16 a[4];
    Sprite sprite;

    while (read_exactly(a, sizeof a) && read_exactly(case_picture, PICTURE_BYTES)) {
        unsigned freed, resources_released;
        int i;

        case_picture_length = (uint16_t)a[3];
        /* The original's data holds the letters; the oracle's globals start nought. */
        __builtin_memcpy(&g_sprt_type, "SPRT", sizeof g_sprt_type);
        g_hinstance = PROGRAM;
        g_resource_lib_count = 0;
        for (i = 0; i < BLOCK_COUNT; i++)
            block_lent[i] = 0;
        __builtin_memset(&sprite, 0, sizeof sprite);
        if (a[0]) {
            sprite.handle = MSAllocateHandle(16);
            if (a[1])
                sprite.bits = MSHLock(sprite.handle);
        }
        freed = blocks_freed;
        resources_released = resources_freed;
        Sprite_Init(&sprite, a[2]);
        write_i16(sprite.hx);
        write_i16(sprite.hy);
        write_rect(&sprite.bounds);
        write_rect(&sprite.area);
        write_i16(sprite.key);
        write_i16(sprite.handle != 0);
        write_i16(sprite.bits != 0);
        write_i16(blocks_freed - freed);
        write_i16(resources_freed - resources_released);
        if (sprite.bits != 0)
            write_exactly(sprite.bits, PICTURE_BYTES - 25);
        else
            for (i = 0; i < PICTURE_BYTES - 25; i++)
                write_exactly("", 1);
    }
}

/* case: whether the sprite holds memory (16-bit), whether that memory is held (16-bit), and
 * whether to unlock it (16-bit) rather than lock it. answer: whether the sprite then holds
 * its memory in place, and whether at the memory's own place. */
static void run_sprite_lock_cases(void)
{
    i16 a[3];
    Sprite sprite;
    int i;

    while (read_exactly(a, sizeof a)) {
        for (i = 0; i < BLOCK_COUNT; i++)
            block_lent[i] = 0;
        __builtin_memset(&sprite, 0, sizeof sprite);
        if (a[0]) {
            sprite.handle = MSAllocateHandle(16);
            if (a[1])
                sprite.bits = MSHLock(sprite.handle);
        }
        if (a[2])
            Sprite_Unlock(&sprite);
        else
            Sprite_Lock(&sprite);
        write_i16(sprite.bits != 0);
        write_i16(sprite.handle != 0 && sprite.bits == MSHLock(sprite.handle));
    }
}

const struct oracle_runner resource_system_runners[] = {
    { "MSGetResource", run_resource_steps_cases },
    { "Sprite_Init", run_sprite_init_cases },
    { "Sprite_Lock", run_sprite_lock_cases },
};
const unsigned resource_system_runner_count = sizeof resource_system_runners / sizeof resource_system_runners[0];
