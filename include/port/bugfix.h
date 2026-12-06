/* bugfix.h -- one switch for the port's fixes to bugs the 1995 game shipped with.
 *
 * port_bugfixes() is 1 unless PORT_ORIGINAL_BUGS is set to a non-zero value. Every fix that
 * changes what the game does asks it first, so PORT_ORIGINAL_BUGS=1 plays exactly like the
 * original (tests/lockstep.py sets it). A fix that only stops a write past the end of a
 * heap block does not ask: the original's result there was whatever lay beyond the block.
 */
#ifndef PORT_BUGFIX_H
#define PORT_BUGFIX_H

#ifdef __cplusplus
extern "C" {
#endif

int port_bugfixes(void);

#ifdef __cplusplus
}
#endif

#endif
