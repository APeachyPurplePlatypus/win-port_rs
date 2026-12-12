//! The score page of the reports: how the game scores the player, a line for each part of
//! the score, and the score itself, which is worked out whether or not the page is drawn.

use crate::arithmetic::{min_int_1058_be68, minimax};
use crate::colonist::{colonist_icon, COLONIST_FROM_DOCKS, CONVERT, CRIMINAL, INDENTURED_SERVANT};
use crate::colony_people::get_specialty;
use crate::current::{set_colony, set_europe};
use crate::drawing::{font_height_1058_be4f, Font, Port};
use crate::drawn_icons::{pop_guy, IconGrid};
use crate::fathers::{self, Father, FATHER_COUNT};
use crate::fixed_answers::write_in_color;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon::unit_icon;
use crate::nation::{
    has_father, Nation, BELLS_OFFSET, EUROPEAN_NATION_COUNT, FLAGS_OFFSET, GOLD_OFFSET,
    INDEPENDENT_FLAG, LEADER_NAME_OFFSET, VILLAGES_BURNED_OFFSET,
};
use crate::nation_words::get_true_adjective;
use crate::record::{field_position, table_byte, table_i16, table_i32};
use crate::screen_area::{rect_height_1058_bd4c, rect_width_1058_bd2d, Rect};
use crate::screen_titles::word_of;
use crate::text::{
    append_text, close_string, colon_string, open_string, percent_string, plus_string, say_bucks,
    say_number, say_string, space_string, strings, terminated_text,
};
use crate::unit_facts::{job_of_unit, unit_record};
use crate::window_classes::ReportWindowParts;
use crate::window_system::msget_text_length_1058_be29;

const ROUTINE: &str = "ReportWin_Score";
const LINE_BYTES: usize = 0x50;

const MISC_OF_THE: usize = 19;
const MISC_GOLD: usize = 59;
const MISC_REBEL: usize = 69;
const MISC_SENTIMENT: usize = 71;
const MISC_COLONIZATION_SCORE: usize = 114;
const MISC_CITIZENS: usize = 115;
const MISC_INDEPENDENCE: usize = 116;
const MISC_VILLAGES_BURNED: usize = 117;
const MISC_ACHIEVED: usize = 119;
const MISC_TOTAL_SCORE: usize = 121;
const MISC_SCORING_COMPLETE: usize = 126;
const MISC_CONTINENTAL_CONGRESS: usize = 134;
const MISC_EARLY_REVOLUTION: usize = 142;
const MISC_PRIOR_NATIONS: usize = 143;
const BELLS_GOODS: usize = 18;

const LINE_COLOR: u8 = 0xc;
const SCORED_COLOR: u8 = 0xfa;
const FATHER_NAME_COLOR: u8 = 0xfa;
const CENTRED: i16 = 0x10;
const PLAIN: i16 = 0;
const LEFT_ALIGNED: i16 = 5;
const TITLE_ACROSS: i16 = 0x140;
const TITLE_DOWN: i16 = 0xf;
const SCORED_DOWN: i16 = 0x61;
const HEADING_DOWN: i16 = TITLE_DOWN + 0x1a;
const MARGIN: i16 = 0x20;
const CITIZENS_DOWN: i16 = 0x37;
const PEOPLE_GRID_BELOW_CITIZENS: i16 = 0x12;
const CONGRESS_BELOW_PEOPLE: i16 = 0x28;
const FATHERS_BELOW_CONGRESS: i16 = 0x1d;
const FATHER_COLUMN_WIDTH: i16 = 0x96;
const LAST_FATHER_COLUMN: i16 = 0x258;
const GAP_BELOW_A_FATHER_LINE: i16 = 3;
const LOWEST_FATHER_LINE: i16 = 0x120;
const HIGHEST_BELOW_CONGRESS: i16 = 0x12c;
const LINE_STEP: i16 = 0x21;
const LAST_LINE_STEP: i16 = 0x11;
const GAP_AFTER_A_TERM: i16 = 0x28;

const POINTS_PER_SPECIALIST: i16 = 4;
const POINTS_PER_DOCKS_COLONIST: i16 = 2;
const POINTS_PER_UNFREE_COLONIST: i16 = 1;
const POINTS_PER_FATHER: i16 = 5;
const GOLD_PER_POINT: i32 = 1000;
const BELLS_PER_POINT: i16 = 100;
const MOST_BELL_POINTS: i16 = 100;
const LAST_YEAR_OF_EARLY_REVOLUTION: i16 = 1780;
const POINTS_PER_EARLY_YEAR: i16 = 2;
const YEARS_PER_CENTURY: i16 = 100;
const WHOLE_SHARE: i16 = 100;
/// The score is multiplied by eight eighths more, halved for each other power that won its
/// independence first.
const EIGHTHS_BONUS: i16 = 8;
const EIGHTHS_SHIFT: u32 = 3;
/// The pictures of a unit that is shown by the colonist it carries.
const COLONIST_UNIT_PICTURES: std::ops::RangeInclusive<i16> = 0x4a..=0x4e;

const BAR_LEFT: i16 = 0x23;
const BAR_TOP_ABOVE_THE_BOTTOM: i16 = 0x2d;
const BAR_BOTTOM_ABOVE_THE_BOTTOM: i16 = 0x1f;
const BAR_RIGHT_MARGIN: i16 = 0x23;
const LONGEST_BAR_MARGIN: i16 = 0x46;
const BAR_BACKGROUND_COLOR: i16 = 0xf8;
const BAR_COLOR: i16 = 0xfa;

/// The original's `ReportWin_Score`: the player's score, and, where `draw` is not nought,
/// the score page: the game's title, a line for its people with their pictures, the
/// founding fathers, and a line for each other part of the score, then the total and a bar
/// as long as a quarter of it. Two lines are written whether or not the page is drawn
/// (B22). Once the game has been scored at its end, the page says so and the score is
/// nought.
///
/// Panics for a line longer than the 80 bytes the original writes it in, and for a word
/// past its table.
pub fn report_win_score(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ReportWindowParts,
    draw: i16,
) -> i16 {
    let page = ScorePage {
        port: window.child.window.port,
        frame: window.child.frame.rect,
        is_drawn: draw != 0,
    };
    let (declaration_hundreds, declaration_rest) = game.header.declaration_year();
    let declaration_year = i16::from(declaration_rest)
        .wrapping_add(i16::from(declaration_hundreds).wrapping_mul(YEARS_PER_CENTURY));
    let nation = game.header.player_nation();
    let earlier_independent_powers = other_independent_powers(game, nation);
    if page.is_drawn {
        page.write_title(game, host);
        if game.header.is_scoring_complete() {
            page.write_scoring_complete(game, host);
            return 0;
        }
        page.write_game_heading(game, host, nation);
    }

    let people = count_people(game, host, &page, nation);
    let mut down = game.icon_grid.y.wrapping_add(CONGRESS_BELOW_PEOPLE);
    let fathers = count_fathers(game, host, &page, nation, down);
    down = if down <= LOWEST_FATHER_LINE {
        HIGHEST_BELOW_CONGRESS
    } else {
        down.wrapping_add(LINE_STEP)
    };

    set_europe(game, nation);
    let mut line = TermLine::new(down);
    let gold = score_gold(game, host, &page, &mut line);
    let villages = score_burned_villages(game, host, &page, &mut line);

    line = TermLine::new(down.wrapping_add(LINE_STEP));
    let sentiment = score_rebel_sentiment(game, host, &page, &mut line);
    let is_early_revolution =
        game.header.is_revolution_won() && declaration_year < LAST_YEAR_OF_EARLY_REVOLUTION;
    let early_years = if is_early_revolution {
        score_early_revolution(game, host, &page, &mut line, declaration_year)
    } else {
        0
    };
    if sentiment != 0 || is_early_revolution {
        line.down = line.down.wrapping_add(LINE_STEP);
    }

    line.across = MARGIN;
    let bells = score_bells(game, host, &page, &mut line);
    let independence_share = if game.header.is_revolution_won() {
        score_independence(game, host, &page, &mut line, earlier_independent_powers)
    } else {
        0
    };
    if game.header.is_intervention_declared() || game.header.is_revolution_won() {
        line.down = line.down.wrapping_add(LAST_LINE_STEP);
    }

    let mut total = [
        people,
        gold,
        sentiment,
        fathers,
        bells,
        villages,
        early_years,
    ]
    .into_iter()
    .fold(0i16, i16::wrapping_add);
    if independence_share != 0 {
        total = with_independence_bonus(total, earlier_independent_powers);
    }
    if page.is_drawn {
        page.write_total(game, host, line.down, total);
    }
    total
}

/// How many of the European powers other than `nation` have won their independence.
fn other_independent_powers(game: &Game, nation: i16) -> i16 {
    let mut count: i16 = 0;
    for power in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if power == nation {
            continue;
        }
        if nation_byte(game, power, FLAGS_OFFSET) & INDEPENDENT_FLAG != 0 {
            count += 1;
        }
    }
    count
}

/// The score multiplied by eight eighths more, halved for each other power that won its
/// independence first, in 32 bits and cut back to 16.
fn with_independence_bonus(total: i16, earlier_independent_powers: i16) -> i16 {
    let bonus_eighths = EIGHTHS_BONUS >> earlier_independent_powers;
    let scaled = i32::from(total) * (i32::from(bonus_eighths) + i32::from(EIGHTHS_BONUS));
    (scaled >> EIGHTHS_SHIFT) as i16
}

/// The points a colonist of a speciality is worth.
fn points_of_colonist(specialty: i16) -> i16 {
    match specialty {
        COLONIST_FROM_DOCKS => POINTS_PER_DOCKS_COLONIST,
        INDENTURED_SERVANT | CRIMINAL | CONVERT => POINTS_PER_UNFREE_COLONIST,
        _ => POINTS_PER_SPECIALIST,
    }
}

/// The speciality a unit is scored by where the original has not yet set one.
const SPECIALTY_NEVER_SET: i16 = 0;

/// Counts the points of the colonists of `nation`'s colonies, and of its units with a job,
/// and those of the rebels after independence is declared, drawing a picture of each on
/// the page's grid of people; then writes the line that gives their points.
fn count_people(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    nation: i16,
) -> i16 {
    game.icon_grid = IconGrid {
        x: MARGIN,
        y: CITIZENS_DOWN + PEOPLE_GRID_BELOW_CITIZENS,
    };
    let mut points: i16 = 0;
    let mut specialty = None;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if !counts_for(game, record.nation(), nation as u8) {
            continue;
        }
        for person in 0..i16::from(record.population()) {
            let person_specialty = get_specialty(game, person);
            specialty = Some(person_specialty);
            page.draw_person(game, host, colonist_icon(person_specialty));
            points = points.wrapping_add(points_of_colonist(person_specialty));
        }
    }
    for unit_index in 0..game.header.unit_count() {
        let owner = unit_record(game, unit_index).owner_nation();
        let is_rebel_unit =
            game.header.is_independence_declared() && game.header.mother_country() == nation;
        if owner != nation as u8 && !is_rebel_unit {
            continue;
        }
        if job_of_unit(game, unit_index) < 0 {
            continue;
        }
        let mut picture = unit_icon(game, unit_index);
        if COLONIST_UNIT_PICTURES.contains(&picture) {
            let unit_specialty = i16::from(unit_record(game, unit_index).specialty().0);
            specialty = Some(unit_specialty);
            picture = colonist_icon(unit_specialty);
        }
        page.draw_person(game, host, picture);
        // BUG(1995) B90: a unit not shown as an untrained colonist is scored by the
        // speciality of the colonist counted before it.
        let scored_specialty = specialty.unwrap_or(SPECIALTY_NEVER_SET);
        points = points.wrapping_add(points_of_colonist(scored_specialty));
    }
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_string(&mut text, &game.text_pool, get_true_adjective(game, nation));
        space_string(&mut text);
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_CITIZENS]);
        colon_string(&mut text);
        space_string(&mut text);
        plus_string(&mut text);
        say_number(&mut text, points);
        page.write_line(
            host,
            &text,
            LINE_COLOR,
            &game.fonts.heading,
            MARGIN,
            CITIZENS_DOWN,
        );
    }
    points
}

/// Whether a colony of `owner` counts toward `nation`'s score: its own, and after
/// independence is declared those of the rebels.
fn counts_for(game: &Game, owner: u8, nation: u8) -> bool {
    owner == nation
        || game.header.is_independence_declared() && owner == game.header.mother_country() as u8
}

/// Counts the points of `nation`'s founding fathers and writes their names, four across, in
/// as many lines as fit; then writes the line that gives their points, `down` the page,
/// whether or not the page is drawn.
fn count_fathers(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    nation: i16,
    down: i16,
) -> i16 {
    let mut points: i16 = 0;
    let mut across = MARGIN;
    let mut names_down = down.wrapping_add(FATHERS_BELOW_CONGRESS);
    let name_font = game.fonts.info_large;
    for father in 0..FATHER_COUNT as i16 {
        if !has_father(&game.nations, nation, father) {
            continue;
        }
        points = points.wrapping_add(POINTS_PER_FATHER);
        if !page.is_drawn {
            continue;
        }
        let mut name = [0u8; LINE_BYTES];
        say_string(&mut name, &game.text_pool, father_name(game, father));
        if names_down <= LOWEST_FATHER_LINE {
            page.write_line(
                host,
                &name,
                FATHER_NAME_COLOR,
                &name_font,
                across,
                names_down,
            );
        }
        across = across.wrapping_add(FATHER_COLUMN_WIDTH);
        if across > LAST_FATHER_COLUMN {
            across = MARGIN;
            names_down = names_down
                .wrapping_add(font_height_1058_be4f(&name_font))
                .wrapping_add(GAP_BELOW_A_FATHER_LINE);
        }
    }
    let mut text = [0u8; LINE_BYTES];
    say_string(&mut text, &game.text_pool, get_true_adjective(game, nation));
    space_string(&mut text);
    say_string(
        &mut text,
        &game.text_pool,
        game.misc_words[MISC_CONTINENTAL_CONGRESS],
    );
    colon_string(&mut text);
    plus_string(&mut text);
    say_number(&mut text, points);
    // BUG(1995) B22: the fathers' points are written whether or not the page is drawn.
    page.write_line(host, &text, LINE_COLOR, &game.fonts.heading, MARGIN, down);
    points
}

/// A point for each thousand of gold the current power has, once it has a thousand.
fn score_gold(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
) -> i16 {
    let gold = current_nation_i32(game, GOLD_OFFSET);
    if gold < GOLD_PER_POINT {
        return 0;
    }
    let points = (gold / GOLD_PER_POINT) as i16;
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_GOLD]);
        colon_string(&mut text);
        open_string(&mut text);
        say_bucks(&mut text, gold);
        close_string(&mut text);
        space_string(&mut text);
        plus_string(&mut text);
        say_number(&mut text, points);
        line.across = write_in_color(
            line.across,
            line.down,
            i16::from(game.data_tables.colour_table[0]),
        );
        page.write_term(game, host, line, &text);
    }
    points
}

/// Points taken off for each village the current power has burned, more on harder levels.
fn score_burned_villages(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
) -> i16 {
    let villages_burned = i16::from(current_nation_byte(game, VILLAGES_BURNED_OFFSET));
    if villages_burned == 0 {
        return 0;
    }
    let difficulty_factor = i16::from(game.header.difficulty()).wrapping_add(1);
    let points = villages_burned
        .wrapping_mul(difficulty_factor)
        .wrapping_neg();
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_number(&mut text, villages_burned);
        space_string(&mut text);
        say_string(
            &mut text,
            &game.text_pool,
            game.misc_words[MISC_VILLAGES_BURNED],
        );
        colon_string(&mut text);
        space_string(&mut text);
        say_number(&mut text, points);
        page.write_term(game, host, line, &text);
    }
    points
}

/// A point for each percent of the colonists who back independence.
fn score_rebel_sentiment(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
) -> i16 {
    let points = game.header.rebel_sentiment();
    if points == 0 {
        return 0;
    }
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_REBEL]);
        space_string(&mut text);
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_SENTIMENT]);
        colon_string(&mut text);
        space_string(&mut text);
        plus_string(&mut text);
        say_number(&mut text, points);
        page.write_term(game, host, line, &text);
    }
    points
}

/// Two points for each year before 1780 that independence was declared in.
fn score_early_revolution(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
    declaration_year: i16,
) -> i16 {
    let points = LAST_YEAR_OF_EARLY_REVOLUTION
        .wrapping_sub(declaration_year)
        .wrapping_mul(POINTS_PER_EARLY_YEAR);
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_string(
            &mut text,
            &game.text_pool,
            game.misc_words[MISC_EARLY_REVOLUTION],
        );
        space_string(&mut text);
        open_string(&mut text);
        say_string(&mut text, &game.text_pool, season_word(game));
        space_string(&mut text);
        say_number(&mut text, game.header.year());
        close_string(&mut text);
        colon_string(&mut text);
        space_string(&mut text);
        plus_string(&mut text);
        say_number(&mut text, points);
        page.write_term(game, host, line, &text);
    }
    points
}

/// Once the intervention is declared, a point for each hundred bells the current power has,
/// a hundred at most, written whether or not the page is drawn.
fn score_bells(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
) -> i16 {
    if !game.header.is_intervention_declared() {
        return 0;
    }
    let bells = current_nation_i16(game, BELLS_OFFSET);
    if bells < BELLS_PER_POINT {
        return 0;
    }
    let points = min_int_1058_be68(bells / BELLS_PER_POINT, MOST_BELL_POINTS);
    let mut text = [0u8; LINE_BYTES];
    say_string(
        &mut text,
        &game.text_pool,
        game.goods_name_words[BELLS_GOODS],
    );
    colon_string(&mut text);
    plus_string(&mut text);
    say_number(&mut text, points);
    // BUG(1995) B22: the bells' points are written whether or not the page is drawn.
    page.write_term(game, host, line, &text);
    points
}

/// The share of the bonus for independence the player has, in percent: the whole, halved
/// for each other power that won its independence first.
fn score_independence(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &ScorePage,
    line: &mut TermLine,
    earlier_independent_powers: i16,
) -> i16 {
    let share = WHOLE_SHARE >> earlier_independent_powers;
    if page.is_drawn {
        let mut text = [0u8; LINE_BYTES];
        say_string(
            &mut text,
            &game.text_pool,
            game.misc_words[MISC_INDEPENDENCE],
        );
        space_string(&mut text);
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_ACHIEVED]);
        if earlier_independent_powers != 0 {
            space_string(&mut text);
            open_string(&mut text);
            say_number(&mut text, earlier_independent_powers);
            space_string(&mut text);
            say_string(
                &mut text,
                &game.text_pool,
                game.misc_words[MISC_PRIOR_NATIONS],
            );
            close_string(&mut text);
        }
        colon_string(&mut text);
        plus_string(&mut text);
        say_number(&mut text, share);
        percent_string(&mut text);
        page.write_term(game, host, line, &text);
    }
    share
}

fn season_word(game: &Game) -> i16 {
    word_of(&game.data_words.seasons, game.header.season(), ROUTINE)
}

fn father_name(game: &Game, father: i16) -> i16 {
    table_i16(
        &game.fathers,
        field_position::<Father>(father, fathers::NAME_OFFSET),
        ROUTINE,
    )
}

fn nation_byte(game: &Game, nation: i16, offset: usize) -> u8 {
    table_byte(
        &game.nations,
        field_position::<Nation>(nation, offset),
        ROUTINE,
    )
}

fn current_nation_byte(game: &Game, offset: usize) -> u8 {
    nation_byte(game, game.current.nation, offset)
}

fn current_nation_i16(game: &Game, offset: usize) -> i16 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_i16(&game.nations, position, ROUTINE)
}

fn current_nation_i32(game: &Game, offset: usize) -> i32 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_i32(&game.nations, position, ROUTINE)
}

/// Where the next part of a line of the score's parts is written.
struct TermLine {
    across: i16,
    down: i16,
}

impl TermLine {
    fn new(down: i16) -> TermLine {
        TermLine {
            across: MARGIN,
            down,
        }
    }
}

/// The score page: the report window's port and frame, and whether the page is drawn.
struct ScorePage {
    port: Port,
    frame: Rect,
    is_drawn: bool,
}

impl ScorePage {
    fn write_line(
        &self,
        host: &mut impl Drawing,
        text: &[u8],
        color: u8,
        font: &Font,
        across: i16,
        down: i16,
    ) {
        let text = terminated_text(text, 0, ROUTINE);
        self.write_aligned(host, text, color, font, (across, down), LEFT_ALIGNED);
    }

    fn write_aligned(
        &self,
        host: &mut impl Drawing,
        text: &[u8],
        color: u8,
        font: &Font,
        (across, down): (i16, i16),
        alignment: i16,
    ) {
        host.set_text_color(color);
        host.draw_text(
            &self.port,
            font,
            text,
            self.frame.left.wrapping_add(across),
            self.frame.top.wrapping_add(down),
            alignment,
        );
    }

    /// Writes one part of the score where the line has reached, and moves past it.
    fn write_term(
        &self,
        game: &Game,
        host: &mut (impl Drawing + WindowSystem),
        line: &mut TermLine,
        text: &[u8],
    ) {
        let heading_font = game.fonts.heading;
        self.write_line(
            host,
            text,
            LINE_COLOR,
            &heading_font,
            line.across,
            line.down,
        );
        let width =
            msget_text_length_1058_be29(host, &heading_font, terminated_text(text, 0, ROUTINE));
        line.across = line
            .across
            .wrapping_add(width)
            .wrapping_add(GAP_AFTER_A_TERM);
    }

    fn draw_person(&self, game: &mut Game, host: &mut impl Drawing, picture: i16) {
        if self.is_drawn {
            pop_guy(game, host, &self.port, &self.frame, picture);
        }
    }

    fn write_title(&self, game: &Game, host: &mut impl Drawing) {
        let title = strings(&game.text_pool, game.misc_words[MISC_COLONIZATION_SCORE]);
        self.write_aligned(
            host,
            title,
            LINE_COLOR,
            &game.fonts.report,
            (TITLE_ACROSS, TITLE_DOWN),
            CENTRED,
        );
    }

    fn write_scoring_complete(&self, game: &Game, host: &mut impl Drawing) {
        let text = strings(&game.text_pool, game.misc_words[MISC_SCORING_COMPLETE]);
        self.write_aligned(
            host,
            text,
            SCORED_COLOR,
            &game.fonts.small,
            (TITLE_ACROSS, SCORED_DOWN),
            PLAIN,
        );
    }

    /// Writes the level, the leader, the power and the season and year the game has reached.
    fn write_game_heading(&self, game: &Game, host: &mut impl Drawing, nation: i16) {
        let difficulty = i16::from(game.header.difficulty());
        let leader = terminated_text(
            &game.nation_texts[nation as usize].0,
            LEADER_NAME_OFFSET,
            ROUTINE,
        );
        let mut text = [0u8; LINE_BYTES];
        say_string(
            &mut text,
            &game.text_pool,
            word_of(&game.difficulty_words, difficulty, ROUTINE),
        );
        space_string(&mut text);
        append_text(&mut text, leader, ROUTINE);
        space_string(&mut text);
        say_string(&mut text, &game.text_pool, game.misc_words[MISC_OF_THE]);
        space_string(&mut text);
        say_string(&mut text, &game.text_pool, get_true_adjective(game, nation));
        colon_string(&mut text);
        say_string(&mut text, &game.text_pool, season_word(game));
        space_string(&mut text);
        say_number(&mut text, game.header.year());
        self.write_aligned(
            host,
            terminated_text(&text, 0, ROUTINE),
            LINE_COLOR,
            &game.fonts.heading,
            (TITLE_ACROSS, HEADING_DOWN),
            PLAIN,
        );
    }

    /// Writes the total, and draws a bar a quarter of it long over one as long as the
    /// report is wide.
    fn write_total(
        &self,
        game: &Game,
        host: &mut (impl Drawing + WindowSystem),
        down: i16,
        total: i16,
    ) {
        let mut text = [0u8; LINE_BYTES];
        say_string(
            &mut text,
            &game.text_pool,
            game.misc_words[MISC_TOTAL_SCORE],
        );
        colon_string(&mut text);
        say_number(&mut text, total);
        let mut line = TermLine::new(down);
        self.write_term(game, host, &mut line, &text);

        let height = rect_height_1058_bd4c(&self.frame);
        let width = rect_width_1058_bd2d(&self.frame);
        let longest_bar = width.wrapping_sub(LONGEST_BAR_MARGIN);
        let background = self.bar_area(height, width.wrapping_sub(BAR_RIGHT_MARGIN));
        host.fill_area(&self.port, &background, BAR_BACKGROUND_COLOR);
        let bar_length = minimax(total >> 2, 0, longest_bar);
        let bar = self.bar_area(height, bar_length.wrapping_add(BAR_LEFT));
        host.fill_area(&self.port, &bar, BAR_COLOR);
    }

    fn bar_area(&self, height: i16, right: i16) -> Rect {
        Rect {
            left: BAR_LEFT,
            top: height.wrapping_sub(BAR_TOP_ABOVE_THE_BOTTOM),
            right,
            bottom: height.wrapping_sub(BAR_BOTTOM_ABOVE_THE_BOTTOM),
        }
        .offset_by(self.frame.left, self.frame.top)
    }
}
