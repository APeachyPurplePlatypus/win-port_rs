/* bugfix.c -- the switch behind include/port/bugfix.h.
 *
 * The port fixes a few bugs the 1995 game shipped with. PORT_ORIGINAL_BUGS=1 (any non-zero
 * value) turns those fixes off, so the port plays exactly like the original again; the
 * lockstep comparison with the original needs that, and tests/lockstep.py sets it.
 */
#include <stdlib.h>

#include "port/bugfix.h"

static int fixes = -1;

int port_bugfixes(void)
{
    if (fixes < 0) {
        const char *env = getenv("PORT_ORIGINAL_BUGS");
        fixes = (env != NULL && atoi(env) != 0) ? 0 : 1;
    }
    return fixes;
}
