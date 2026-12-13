# Bugs of the 1995 game

A record of the defects known in *Colonization for Windows* (1995), kept so that the Rust port
can carry each one over on purpose. Until v1.0 the rule is the same for all of them: **the port
behaves as the original does.** Nothing here is fixed before v1.0. After v1.0 this list is the
work queue (issue #2).

Each entry says what happens, how well it is established, and what a faithful port has to do
to keep it. Routines are named as they are in `src/game`, `src/gfx` and `src/platform`.

How well established:

- **reproduced**: the real routine was compiled and run in a test, and showed the behaviour;
- **read**: found by reading the routine, or annotated in its source comment; not run;
- **reported**: reported by players of the DOS or Windows game; not found in the source yet.

## A. Reproduced

| ID | Routine | What happens | To keep it 1:1 |
| --- | --- | --- | --- |
| A1 | `make_fake_unit` | The throwaway unit that stands in for a defender (or for the computer's pioneer) gets five fields stamped: owner, type, home, mission, cargo count. Every other byte is whatever the slot held last. `get_defense` reads its `orders`: a leftover FORTIFIED raises an empty village's defence from 12 to 16. | The unit table must be one array with a live count, where deleting the last unit leaves its bytes in place and `delete_unit` leaves a copy of the old last record past the new end. The throwaway unit is created in that slot without clearing it. |
| A2 | `use_tools` (through `colony_plan`) | The computer's colony plan does road and field work with a throwaway pioneer. `use_tools` takes 20 from its leftover tools byte; if fewer than 20 remain it changes the type to a colonist, and `blow_fake_unit`, which only removes the throwaway type, leaves the unit on the map. A leftover of 20 to 39 triggers it; a computer pioneer carries exactly 20. | Same slot behaviour as A1; `use_tools` does not test for the throwaway type. |
| A3 | `use_tools` | The tools byte is unsigned 8-bit. A unit with 10 tools ends at 246 and stays a pioneer; a leftover 255 becomes 235. | `wrapping_sub(20)` on a `u8`, then the `< 20` test. Not a checked or saturating subtraction. |
| A4 | `perform_orders_route` | A trade route skips unloading a goods the nation has boycotted at every stop, colonies included, so a route between two colonies carries it back and forth. | Test the boycott before the stop's kind, as the original does. |

A5, `ask_choice`: the two string copies are allocated `STRLEN(s + 1)` bytes and then written
whole, two bytes past the block; an empty string is read past its end. Established by reading.
This one has no game-visible result to preserve, and Rust strings cannot reproduce it: port it
as a correct copy.

## B. Read in the source

Game rules:

| ID | Routine | What happens |
| --- | --- | --- |
| B1 | `combat_fight` | The stand-in defender is released before the losing branch runs; its index is then passed on as the winner and as the unit to promote. The code reads and writes the record one past the live count. |
| B2 | `best_defender` | Both callers pass a nation number where a unit index is used, so units 0 to 11 stand in for the attacker when the artillery adjustments are made. |
| B3 | `negotiate_europe` | The goods handed over are indexed by a leftover loop counter (4 in an ordinary game), not by the goods the message names. |
| B4 | `tribe_trade` | The "last bought" marker compares a unit index with goods numbers; only units 8 and 15 clear it. |
| B5 | `new_turn_colony` | Overflow accounting adds the goods index to the nation's total, not the amount sold. |
| B6 | `special_kill` | The search loop steps once past its match: the tax cut is read from the next record, past the table for the last entry, and record 0 is skipped. The message it prepares is never shown. For the last entry the byte read is the third of the bonus resources' values, which follow the table; the port reads that byte, as a signed one. |
| B7 | `indian_make_peace` | Arguments reversed in the anger lookup; reads the four records before the tribe table. |
| B8 | `revolution` | A claim bit is cleared by nation number instead of by the nation's bit; nothing is cleared for nation 0. |
| B9 | `lost_city_exploration` | The shrine outcome tests a village index where a distance was meant. |
| B10 | `king_invasion` | The defence pass reads a unit index before it is set for that square; one rejection test can never be true. |
| B11 | `foreign_country` | A flag is read from the record before the unit table. |
| B12 | `job_available` | The human-colony test indexes nation records by colony index; only colonies 0 to 3 can pass. |
| B13 | `preassign_colonist_to_field` | Reads a terrain value that is unset outside a food shortage; the price is counted twice. |
| B14 | `map_find_continents` | A merged region's count is doubled instead of summed. |
| B15 | `move_to`, `close_move` | The river bonus goes to every neighbour in the same row; a tie-break compares a value with itself. |
| B16 | `colony_plan` | A teacher is paid for at a different price from the one checked; a promotion reads a stale loop variable; one score reads eight bytes before the goods-value table. |
| B17 | `plan_move` | A centre-square bonus is tested against the map corner; a coast test reads an unset variable; a cargo amount is computed and then replaced; the missionary influence term is overwritten. |
| B18 | `perform_orders_road` | The native alarm for building near a village is tripled at distance 1 because two tests both apply. (Possibly intended.) |
| B19 | `eligible_to_build` | The item a colony is already building stays allowed whatever the rules say, unless the unit whose number equals the item's is a soldier and the colony has the building whose number equals the item's building or unit kind: a construction item is used as a unit's number. |
| B27 | `compute_colonist_yield` | Whether a worker's output is halved depends on the upkeep of the best building of the job's line that stands in the colony. With none standing, or for a job done in no building, the building is number -1 and the upkeep is read from the record before the first building. The table of the tribes' words ends where the buildings' table begins, so the byte read is the high byte of the last tribe's adjective. The port reads that byte. |
| B28 | `route_remove` | When a trade route is removed, a unit on a later route should move down to the route one lower. The lowered route number is written as the unit's stop instead, and the unit keeps its old route number, which now names the route after its own, or none. `route_delete` holds a second copy of the loop, which writes the route. |
| B29 | `is_enemy` | A computer player keeps the peace with another power while the human player, having dealings without peace with that power, is stronger in arms than it or has more colonists than it. The test is written twice, once for the nation that judges and once for the other; the second copy still compares the player's colonists with the judging nation's, not the other's. |
| B63 | `indian_supply_and_demand` | The squares round a village that a colony works are meant to be left out when the village's land is counted for its prices. The test mixes the village's grid of squares with the colony's: it looks up the colony's field by the square's place in the village's grid, takes the village's own square for the colony's, and asks whether the place in the colony's grid, less two each way, is a square inside the map. So a square is left out only when its place in the colony's grid is 3 or 4 each way, and then by the wrong field; land a colony works is otherwise counted as the village's. The port makes the same tests. |
| B64 | `indian_supply_and_demand` | What a village pays for tools is its tribe's level times its size plus one, doubled once and once more for every two points of cold in its land, in a 16-bit number. In cold land the doubling runs the number out of its 16 bits, and what is left is nought or below it: such a village pays nothing for tools, where a village in land a little less cold pays the most. For a level of 3 and a size of 3 that begins at 22 points of cold. The port shifts in 16 bits with the processor's five-bit count. |

Display and files:

| ID | Routine | What happens |
| --- | --- | --- |
| B20 | `PediaWin_DoUnitArticle` | Three icons of the Free Colonist page are drawn at one position. |
| B21 | `Popup_draw` | A wrapped row does not return to the left margin. |
| B22 | `ReportWin_Score` | Two lines are painted whether or not drawing was asked for. |
| B23 | `ReportWin_DoExtendedLaborReport` | The list stops at 30 colonies while the tally counts up to 48. |
| B24 | `build_radio_buttons` | Once a caption contains `~`, the loop index and the character index are the same variable. |
| B25 | `object_message_handler` | Returns an unset value when the window has no palette. |
| B26 | `save_game` | Four unset bytes are written after the seed. Harmless; two saves of one game differ. The port writes four zero bytes there. |
| B65 | `ComputeIconRow` | Where a row of icons does not fit its span, the row's width is halved until it does. For a span narrower than one icon the room left is below nought and no halving of a width gets below nought, so the loop never ends and the program hangs; the same happens for a width that is itself below nought and above the room left. Not shown to happen in play. The port stops with a message naming the routine. |
| B68 | `GamePrefs_LoadPrefs` | Where the preferences file was saved on a desktop of another size, the routine keeps the number the file starts with, resets the preferences and puts the number back; it then goes on to the tail the failed loads take, which resets the preferences again. The number put back is lost, so the save and restore do nothing. The port resets twice. |
| B66 | `read_byte` | After reading its one byte the routine moves the file on by 65,535 bytes, where stepping back one byte would let the byte be read again; and where the read fails, the byte it gives was never set. Nothing in the program calls the routine. The port moves the file on as written, and gives nought for a byte that was not read. |
| B67 | `DrawIconRow` | A row drawn with its spare room spread between the pictures hands that room out a pixel at a time, for as long as a running count is not below the number of pictures asked for, halved as often as the row's width was. Where that halved number is nought the count never gets below it, so the loop never ends and the program hangs. It takes a span exactly one picture wide with three or more pictures asked for and four or more drawn. Not shown to happen in play. The port stops with a message naming the routine. |
| B69 | `save_game`, `load_game_file` | The leaders' traits are four records of four bytes, but both routines move only the first twelve bytes, so the fourth power's traits are not saved. Harmless; `load_data` sets all four from the game's data file when the program starts. |
| B70 | `save_game`, `load_game_file` | The table of each body of land's farmland is sixteen bytes, but both routines move 32 bytes from where it starts: the other sixteen are the count of settlements on each body of land, which lies after it and is saved and loaded on its own as well. Harmless; the second copy holds the same counts. The port writes the farmland and then the settlement counts. |
| B84 | `load_game_file` | A saved game that cannot be opened is reported with 0, the answer for a game loaded, where every other failure has an answer of its own. `load_game` then resets the windows over the game already in memory, as it does after a load. |
| B60 | `strings` | The range test lets a number equal to the count of stored texts through, so the answer is whatever the pool holds after the last stored text; a negative number that is not above the count is counted down through zero as a 16-bit count of texts to step over. The port reads within the pool's own bytes and stops, naming the routine, when the walk would leave them. |
| B61 | `heap_get` | Asking a heap for more bytes than it has left is reported to a routine whose body is empty, and the bytes are handed out all the same, past the end of the heap's block; the count of bytes left wraps below zero. The port reproduces the counts and stops at the routine that would then write past the block, until the original is shown to do so. |
| B62 | `expand_text_template` | For a `%HEX` place the count of zeros to put before the digits is four less the digit count, worked out without a sign, so a number of more than four hexadecimal digits (any above 65,535, and every negative one) gets about 65,536 zeros, written far past the end of the message. The port stops there, until the original is shown to reach it. |
| B63 | `sound_play` | The tune numbered 0x21 is started unlike every other tune. While a disc that is not the game's own is noted, the others play a track of it picked at random and nothing else; this one plays the random track only when its first test finds nothing to stop, and then always starts track 6 as well. |
| B64 | `sound_play` | Three tunes of the music menus (0x29, 0x2d and 0x38) all start track 4 of the disc. Whether that was meant is not known; the port plays what the original plays. |
| B71 | `ScanOcean` | Whether the square is water is kept in a local that is set only for water, so for a land square the test reads whatever the stack held: only a zero there gives the square's class, anything else gives -1. Its one caller, `SetupDitherMap`, asks only about ocean squares, so the game never reaches it. The port takes the unset local as nought, so a land square gives its class. |
| B72 | `Popup_StringPourCalculate` | A word that does not fit on what is left of a line starts a new line and is tried again; a word wider than the popup's whole width (or, for a text with no words, a measure of the empty text that is) never fits, so the loop never ends and the program hangs. Not shown to happen in play. The port stops with a message naming the routine. |
| B73 | `Popup_StringPourCalculate`, `Popup_StringPourDraw` | The lines a popup's text is laid out into have 64 slots, and the slot after the last line is written as well, with no test of either against the room. A text laid out into 64 lines or more writes past the slots into the lengths that follow them; drawing reads the slots until one has no text, with no test either. Not shown to happen in play. The port stops with a message naming the routine, until the original is shown to reach it. |
| B74 | `Popup_StringPourCalculate` | A line shown whole starts the next line at the margin but keeps the width used on the line before it, so a wrapped text after it is wrapped as though that width were already taken, and breaks earlier than it needs to. The port reproduces it. |
| B75 | `Popup_StringPourDraw` | To draw a line the routine writes a zero at the line's end and puts the letter back afterwards, but a `|` in the line jumps past putting it back. Where the line was broken before a space, the zero stays over that space in the popup's text, so laying the text out again would end it there. The port reproduces it. |
| B76 | `ColonyWin_DrawColonists` | The gap between the colony's portraits starts at two pixels and drops by one until the row fits. The gap is a signed byte, so below -128 it wraps round to 127 and the search starts again. Where no gap fits the row (one person wider than the row, or a row too wide even at -128 pixels a gap), the loop never ends and the program hangs. Not shown to happen in play. The port stops with a message naming the routine. |
| B77 | `ColonyWin_DrawTitle` | The title the colony screen shows for a colony the computer runs names the goods the colony wants. A colony that wants none keeps -1 there, and the title names goods word -1: the two bytes before the goods' words, which are the last two values of the bonus resources. The port reads those two bytes as the word; it refuses a number below -1, which no routine has been shown to keep. |
| B78 | `PediaWin_FillStringList` | With an article wanted, the routine walks the list for an entry of the wanted place, then reads that place once more from the entry it stopped at. Where no listed entry has the wanted place, that entry is the null pointer past the list's end, and the place is read from address 0000:0004. Not shown to happen in play. The port stops with a message naming the routine. |
| B79 | `ReportWin_EconReport2` | Page *p* of the economic adviser's colony list shows the power's colonies 17*p*-16 to 17*p*+1, eighteen rows where seventeen were meant, so each page's last colony is also the next page's first. The Next button is offered only when the power has 17(*p*+1) colonies or more, so a power with 19 to 33 colonies never sees those from the 19th on, and one with 36 or more never sees those from the 36th on. The port reproduces it. |
| B80 | `EuropeWin_DrawLandUnit` | A ship waiting in the docks' first row shows the goods in its first hold over its picture. The goods' picture is placed down from the window's left edge where its top edge was meant, so it is drawn as far above or below the ship as the window's left and top edges differ. The port reproduces it. |
| B81 | `MapWin_LeftMouseDown`, `MapWin_TrackMouse`, `MapWin_RightMouseClick` | The map window's mouse routines compare the square under the pointer with the selected unit's square without asking whether a unit is selected. When no unit is waiting for orders the selected unit is -1, and the column and row are read from the record before the unit table. The colonies' table ends where the units' begins, so the two bytes are those of the last colony's stock of cigars, low byte as the column and high byte as the row. A press on the square they name is taken for a press on the selected unit. `MapWin_LeftMouseDown` reads them on every press on the map; the other two read them only while the map shows units, which it does not while no unit is selected. No effect on play has been seen. The port reads those two bytes. |
| B82 | `europe_area_hit_region` | The routine asks which of seven areas of the Europe screen the pointer is in by calling, for each, a routine whose body is empty and testing its answer. The empty routine leaves the answer register as it found it, so every test sees what the register held when `europe_area_hit_region` was entered: anything but nought gives 11, the first area's number, and nought gives 15, no area. Nothing in the program calls the routine. The port takes the unset value as nought, as the C port does, so the routine answers 15. |
| B83 | `ReportWin_OnTradeRouteExtraClick` | The routine closes the report window whose event is being handled without asking whether there is one, where the other routines that close a report do. With no such window, `ReportWin_Done` reads and writes the report's fields from the null pointer. The routine is only installed on a report's own button, so there is always such a window when it is called. Not shown to happen in play. The port stops with a message naming the routine. |
| B85 | `HallOfFame` | When `HALLFAME.DAT` cannot be opened, the routine marks its six places of the table empty by setting their name's first byte and eight of their nine numbers, and leaves the rest of each name and the rank as its stack held them. It then writes the first five places back to the file, those bytes with them, whether or not anything was added. Nothing reads them back except the name, whose first byte is a terminator. The port uses nought for those bytes, so a file it writes may differ from the original's there. |
| B86 | `HallOfFame` | A game too poor for the table is placed in the sixth place, which is not shown, but the fifth place shown is then numbered 6, as if it were that game. |
| B87 | `woodcut_show` | The caption is measured over all its characters but the last, and drawn over all of them, so a caption that ends in a letter is centred to the right of where its measure puts it, by half that letter's width and gap. |
| B88 | `PopupBoxDraw` | The background is filled over a square as wide as the window, where the border below it uses the window's height. Harmless for the one caller's window, wider than it is tall: the fill past the bottom is clipped away. And the background tile is drawn at steps of 47 down and 62 across, as 16-bit numbers, while a step is below the height or width less three; for a height or width within a step of the largest 16-bit number, or within three of the smallest, where taking three wraps it to the largest, the step goes past the largest and wraps below nought, so the loop never ends and the program hangs. Not shown to happen in play: the one caller makes a window 400 by 240. The port stops with a message naming the routine. |
| B89 | `PediaWin_DoJobArticle` | The job's expert and the expert's name are placed beside the job's first building by half the height of a row picture, the one numbered as the building, where the building's own picture, drawn below, has its own height. The expert sits a few pixels higher or lower than meant, by however tall that unrelated picture is. |
| B90 | `ReportWin_Score` | The score counts each unit with a job by the speciality of a colonist, but reads the unit's own speciality only for an equipped unit whose colonist is not trained for its equipment, the one kind of unit `UnitIcon` shows with pictures 0x4a to 0x4e. Every other unit with a job, a colonist on the map, a veteran soldier or dragoon, a hardy pioneer, a seasoned scout, a Jesuit missionary, is scored by the speciality last read, from a colonist counted before it: 1 point after an indentured servant, criminal or convert, 2 after a colonist recruited from the docks, and 4 otherwise. Where no colonist was counted before it, the speciality is a register the routine never set. The port scores such a unit as speciality nought, which is worth 4. |
| B91 | `declaration_of_independence` | The routine loads the letters of the leader's name into an array of 800 pictures made with `new[]` and releases it with a plain `delete`, so only the first picture is let go of. The memory of every other letter's frames stays held, each time the signing is shown. The port lets go of the first picture alone. |
| B92 | `declaration_of_independence` | A character of the leader's name that is not a letter, the space between two names among them, gets no picture and moves the line on by nothing: the width of the space's picture is measured, but only to decide where the line ends. Each such character still takes a letter's place, so the line still rises four pixels for it, and where the name starts with one, its first frame is the space's own picture, which no letter has replaced. |
| B93 | `map_find_continents` | A region numbered past 15, as land on the first or last row inside the map's border always is, is renumbered square by square: the first square takes the next free number and leaves the negative of it in the region's count, for the region's later squares to find, but the counts are unsigned and the test for a negative count finds only a zero one. Each later square of the region takes another free number, until the numbers run out and the rest take 15, and the land's ran-out bit is set. The counts of the numbers taken this way are left holding the negative markers, which `build_map` then counts as regions. |
| B94 | `build_map` | The scatter of hills and mountains places `800 * option + 800` points, reading a fifth world option from the word past the four. That word is 0 in the program and never written, so the original always places 800. The port takes it as 0. |
| B95 | `build_map` | In the scatter of hills and mountains, the chances of a point growing hills and then mountains are set only for a point on flat land. A point on a hill or a mountain uses the chances of the point before it, and where a mountain is the first point, values the routine never set. The port takes those as nought, so the first point grows nothing more. |
| B96 | `build_map` | Thinning the second and third rows from each pole keeps the high bits of what `terrain_at` gives, a kind of terrain numbered below 32, instead of the square's byte. Those bits are always clear, so the squares lose their hills, mountains and river. |
| B97 | `asm_wipe_rows` | Each column of a wipe is shifted by a random number of rows that `wipe_rows` keeps after the shuffled rows, `height` 16-bit numbers into the block, but the blitter reads them `height` bytes in, among the shuffled rows' second half (and the column table argument it is given goes unread). Every pixel is still brought over once over the whole wipe, since a column's shift is the same in every pass; only the pattern differs from the one meant. |
| B98 | `init_letter_sprites` | The window about the game holds 21 letter pictures, but the routine loads 26, numbered 2000 to 2025, into them. The last five would land on the picture that follows the letters, the window's counters and 0x46 bytes past the window. The shipped files have no pictures 2021 to 2025, so those five loads find nothing and change nothing. The port asks for each of the five as the original does, into a picture of its own, and stops with the routine's name if one is found. |
| B99 | `GRPort_NextScanLine`, `GRPort_PrevScanLine`, `Sprite_ExtractSprite` | `GRPort_PixelMap` finds a port's pixel with a huge pointer, but stepping from row to row and along a row moves a far pointer, which wraps inside its 64 kilobytes. On a surface of more than 64 kilobytes, a step that crosses into the next or the previous 64 kilobytes lands at the other end of the same 64 kilobytes, so a cut over that line reads the wrong pixels. The port numbers each 64 kilobytes of a block as the original's system does, and reproduces the wrap. |
| B100 | `Sprite_ExtractSprite` | The rows of a cut are kept in three tables of 640 entries, and a cut of more rows writes past them. The port stops with the routine's name. |
| B101 | `init_sprites` | Each of the 32 small terrain pictures is made by drawing a small background and then the picture's mark, and cutting the result, once for each of the four small backgrounds, but every time into the same picture. Each picture keeps only the last background; the other three are drawn and cut for nothing. Whether a picture for each background was meant is not known: the table has room for only the 32. |
| B102 | `Popup_make_controls` | A popup whose items become radio buttons collects their labels into an array of 41 on the stack. The count of items is cut to 40 first, but the labels are collected from the whole list, so a popup of more than 41 items writes past the array, over the routine's other locals. The port stops with the routine's name. |
| B103 | `Popup_close` | The popup's window is deleted before its controls, and each control's destructor then takes itself out of the chain of controls of the window just freed, reading and writing the freed memory. The boxes for typing in all have the same id, so each also takes out the first of them still in the chain, not itself. Nothing reads that chain again, so the player sees no effect; the port does the same work on the window's parts as they were left. |
| B104 | `Popup_draw` | Drawing a popup that already has its window, as each repaint does, shows its items' controls again: its check boxes where its flags ask for them, its radio buttons otherwise. A popup whose items are a list made a list box instead, and has neither, so the routine reads through the null pointer of controls it never made. The port stops with the routine's name. |
| B105 | `Popup_draw` | Laying its pictures across, the routine draws each picture after the first into an area of its own, then grows the picture's own area by two pixels on each side instead. That area is never set, so it grows again at each repaint. Nothing reads the pictures' areas in that layout, so the player sees no effect; the port does the same. |
| B106 | `Popup_exec` | While the report window shows a report other than the trade routes, the routine keeps colours 0x8e to 0xee of the game's palette on its stack and hides the report; afterwards, whenever the report window shows any report, it sets those colours back from that stack. With the trade routes report shown, nothing was kept there, so the 97 colours are set from whatever the stack held. The port leaves those colours as they are and does not set them. |
| B107 | `Popup_clear` | Clearing a popup sets nearly all of its bookkeeping, but not the width, height and rows of its list, which only a text's `@LISTBOX` line sets. A popup that its caller flags as a list, started from a text with no such line, is sized and given a list box from whatever the popup's memory held: for a popup made on the stack, as `run_text_dialog` and `popup_ask` make theirs, what earlier calls left there. Not shown to happen in play. The port takes the three as nought. |
| B108 | `piss_off` | When a tribe is calmed past a step of five in its alarm at a power, its settlements' anger at that power is cut: to nothing if the tribe's mood fell by more than one level, else to 0x20 if it is now content and 0x60 if not. The routine halves both moods to 0 or 1 before comparing them, so the fall is never more than one and the anger is never cut to nothing. The port does the same. |
| B109 | `ask_port` | The port picker lists ten ports a page once there are more than ten colonies to list, and counts the pages as the colonies divided by ten, rounded up. For a ship that can sail to Europe, the European port takes the first place of the first page, so one more place is needed than the pages hold: with 20, 30 or 40 colonies a ship can reach, the last of them is on no page and cannot be picked. Shown by the comparison with the original routine. The port does the same. |
| B110 | `capture_cargo` | A human whose ship beats a ship carrying more than it has room for picks a cargo slot to take, or "nothing". The popup answers with the picked item's id and one more, and the routine takes one off only for the slots: it looks for the "nothing" item's id itself, which never comes back, so picking "nothing" gives slot 0x63 and says the cargo was not all taken. `special_kill` then unloads slot 0x63 from the beaten ship, which has no such slot and gives back goods -1, passes goods -1 to `stow_cargo` for the winner, and asks again while the winner has room. Shown by the comparison with the original routine. The port does the same. |
| B111 | `special_kill` | A ship damaged or sunk with no winner, as `resolve_raid` has it when braves raid a colony with a ship in port, is taken to have been fought by a privateer, but the winner's record and nation are still read. Setting the repair time, the routine asks whether the winner is a ship by reading the kind of the record before the unit table: the colonies' table ends where the units' begins, so the byte is the low byte of the last colony's stock of cloth, and the time is the shorter unless that byte names a ship. The winner's nation is never set: a person's ship after independence, with no colony of theirs with docks to go to, is sunk instead, the winner named by the adjective of whatever nation the stack held, and the music is changed when that nation is played by a person. The port reads the colony's byte, and takes the unset nation as nought. |
| B112 | `foreign_cargo` | The gold offered for a hold sold at another power's colony is worked out in 16-bit numbers: the colony's power's tax times the hold's worth, then the random cut times the price, each before dividing by a hundred. For ordinary holds these pass 32767 (a hundred goods worth 20 apiece, taxed above 16 percent, or a price above 546 cut by 60 percent) and wrap, so the tax or the cut taken off is wrong and can be negative: the price offered can be more than the goods are worth, or fall to the least of 1. The port works in 16 bits as the original does. |
| B113 | `create_unit` | A new unit is counted in its nation's place of `g_nation_unit_count`, a table of four bytes, one for each European power, whatever the nation. A tribe's unit is counted past the table's end, in the tables that follow it in memory. A unit of the tribes numbered 4 to 7 adds one to a European power's count of colonies (`g_nation_colony_count`). A unit of the tribes numbered 8 to 11 adds one to a power's count of free colonists (`g_nation_free_colonists`). These counts stay wrong until `collect_stats` counts them again. The port adds to the same counts. A nation past 11 would write further into memory; the port stops with a message there, since no caller is known to pass one. |
| B114 | `set_job` | Two moves can fail. A colonist leaving the colony as a unit stays when no unit can be made, because there are too many units. A unit joining a colony that already has 32 people stays outside. Either way the stock is still changed as if the move had been made. The equipment of the person's old job goes back to the colony's stock, and that of the new job is taken from it. So a unit with muskets that fails to join leaves fifty muskets behind and keeps its own. A colonist who fails to leave as a soldier loses the colony fifty muskets. In both cases the routine's answer is never set. The port changes the stock as the original does and takes the unset answer as nought. |

Several of these read outside their table (B1, B6, B7, B11, B16). In the original the result is
whatever the neighbouring data holds. See "Out-of-range reads" in `AGENTS.md` for how the port
handles them.

The random generator: `random_activate` reseeds from the tick count and is called from about
20 routines, the music check among them. In the DOS game the same pattern is blamed for runs of
won or lost fights. It is not shown that the Windows game has such runs. The port keeps every
reseed where the original has it.

## C. Reported by players, not found in the source yet

- Units move between ships that share a square without being activated
- A unit on the demotion ladder is destroyed instead of demoted. `special_kill` was read for
  this: it demotes dragoons, soldiers, continental army, continental cavalry and cavalry when
  the winner is a land unit and neither square is ocean, and no path was found that destroys
  one of them in a land fight. Unexplained.
- European powers attack during peace without a declaration
- A diagonal move avoids the slowdown from adjacent armed ships
- Long routes ignore roads and lakes; native units stall when the way home is blocked
- The tax rate resets to zero after loading a saved game
- Rum buildings accept any number of workers
- After independence the game still behaves as if at war with the Crown
- Route editor: a Europe route cannot be created directly; trouble with 12 routes defined; a
  crash after disbanding a colony that is on a route
- Villages of one tribe turning into another's, colony names changing, units visible in
  unexplored fog (suspected memory corruption; A1, B1 and the out-of-range items are candidates)

A faithful port reproduces these without anyone having to find them, as long as each routine
is ported as written.

## D. Checked and not a bug

- `delete_unit` marking a native unit's home settlement: the home byte is signed, so a unit
  with no home (0xff, which is -1) is skipped as intended. A test confirmed it.

## E. The Windows release

- Water colour cycling was never switched on in 1995. The C port switches it on; it changes
  no game state.
- The cheat menu's Show Colony Sites item does nothing.
- Store copies carry the first 1995 release, without the publisher's later update.

## Fixes already written

Branch `fix/original-game-bugs` holds fixes for A1 to A5 on the C code, a switch
(`PORT_ORIGINAL_BUGS=1`) that restores the 1995 behaviour, and the test that reproduced A1 to
A4. It is not merged and is not part of the baseline. The test is also the worked example of
running one original routine natively with stubs.

## Sources for section C

- https://civilization.fandom.com/wiki/Bugs_(Col)
- https://gamefaqs.gamespot.com/pc/562685-sid-meiers-colonization/faqs/1516
- https://forums.civfanatics.com/threads/re-colonization-sid-meiers-colonization-but-with-qol-updates-and-bugfixes.700134/
