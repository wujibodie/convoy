use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Gauge, Paragraph, Wrap},
    Frame,
};

use crate::game::*;

// ── Color Palette ───────────────────────────────────────────────────────────

struct Palette;
impl Palette {
    const BG: Color = Color::Rgb(20, 12, 8);
    const TEXT: Color = Color::Rgb(220, 200, 170);
    const DIM: Color = Color::Rgb(140, 120, 100);
    const GOLD: Color = Color::Rgb(210, 170, 60);
    const RED: Color = Color::Rgb(190, 60, 50);
    const GREEN: Color = Color::Rgb(80, 160, 80);
    const CYAN: Color = Color::Rgb(60, 150, 160);
    const WHITE: Color = Color::Rgb(240, 230, 210);
    const AMBER: Color = Color::Rgb(200, 150, 50);
}

// ── Helpers ─────────────────────────────────────────────────────────────────

fn block_default(title: &str) -> Block<'_> {
    Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Palette::GOLD))
        .style(Style::default().bg(Palette::BG).fg(Palette::TEXT))
}

fn block_simple(title: &str) -> Block<'_> {
    Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(Palette::DIM))
        .style(Style::default().bg(Palette::BG).fg(Palette::TEXT))
}

// ── Render Entry ────────────────────────────────────────────────────────────

pub fn render(frame: &mut Frame, game: &Game) {
    match game.phase {
        GamePhase::Title => render_title(frame),
        GamePhase::Town => render_town(frame, game),
        GamePhase::TravelSetup => render_travel_setup(frame, game),
        GamePhase::TravelLeg => render_travel_leg(frame, game),
        GamePhase::Event => render_event(frame, game),
        GamePhase::GameOver => render_game_over(frame, game),
    }
}

// ── Title Screen ────────────────────────────────────────────────────────────

fn render_title(frame: &mut Frame) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(3),
            Constraint::Length(8),
            Constraint::Length(4),
        ])
        .margin(4)
        .split(area);

    let title_text = Text::from(vec![
        Line::from(vec![Span::raw("  ╔═══════════════════════╗")]),
        Line::from(vec![Span::raw("  ║     C O N V O Y     ║")]),
        Line::from(vec![Span::raw("  ║       商 隊         ║")]),
        Line::from(vec![Span::raw("  ╚═══════════════════════╝")]),
    ])
    .alignment(Alignment::Center)
    .style(Style::default().fg(Palette::GOLD).add_modifier(Modifier::BOLD));

    let subtitle = Text::from(vec![
        Line::from(vec![Span::styled(
            "A Ming Dynasty Trade Caravan Game",
            Style::default().fg(Palette::DIM).add_modifier(Modifier::ITALIC),
        )]),
    ])
    .alignment(Alignment::Center);

    let story = Text::from(vec![
        Line::from(vec![Span::styled(
            "The year is 1547. You are a merchant leading a caravan\n\
             from the great port of Quanzhou to the provincial capital\n\
             at Fuzhou. Bandits, storms, corrupt officials, and hard\n\
             choices await on the road. Profit is not guaranteed.",
            Style::default().fg(Palette::TEXT),
        )]),
    ])
    .alignment(Alignment::Center);

    let prompt = Text::from(vec![
        Line::from(vec![Span::styled(
            "[ Enter ] to begin your journey    [ Q ] to quit",
            Style::default().fg(Palette::AMBER).add_modifier(Modifier::SLOW_BLINK),
        )]),
    ])
    .alignment(Alignment::Center);

    frame.render_widget(Paragraph::new(title_text).alignment(Alignment::Center), chunks[0]);
    frame.render_widget(Paragraph::new(subtitle).alignment(Alignment::Center), chunks[1]);
    frame.render_widget(Paragraph::new(story).alignment(Alignment::Center).wrap(Wrap { trim: false }), chunks[2]);
    frame.render_widget(Paragraph::new(prompt).alignment(Alignment::Center), chunks[3]);
}

// ── Town / Market Screen ────────────────────────────────────────────────────

fn render_town(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    // Main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // town header
            Constraint::Length(7), // market prices
            Constraint::Min(3),    // cargo
            Constraint::Length(6), // actions
        ])
        .margin(2)
        .split(area);

    // ── Town header with resources ──
    let town_info = format!(
        "{} ({})  —  Day {}  |  Leg {}/4",
        game.current_town_name(),
        game.current_town_chinese(),
        game.days_elapsed,
        game.leg + 1,
    );
    let resource_line = format!(
        "Silver: {}  |  Supplies: {}  |  Morale: {}  |  Wagon: {}%  |  Cargo: {}/{}",
        game.silver,
        game.supplies,
        game.morale,
        game.wagon_health,
        game.cargo_count(),
        MAX_CARGO,
    );

    let block_title = format!("⛩  {}", game.current_town_name());
    let header = Paragraph::new(vec![
        Line::from(Span::styled(&town_info, Style::default().fg(Palette::GOLD).add_modifier(Modifier::BOLD))),
        Line::from(Span::raw("")),
        Line::from(Span::styled(&resource_line, Style::default().fg(Palette::WHITE))),
    ])
    .block(block_default(&block_title))
    .alignment(Alignment::Center);

    frame.render_widget(header, chunks[0]);

    // ── Market Prices ──
    let desc = TOWNS[game.current_town].description;
    let mut market_items = vec![Line::from(Span::styled(desc, Style::default().fg(Palette::DIM).italic()))];
    market_items.push(Line::from(Span::raw("")));
    market_items.push(Line::from(Span::styled(
        format!("{:>8}  {:>18}  {:>8}  {:>8}", "Item", "Buy", "Sell", "Have"),
        Style::default().fg(Palette::CYAN),
    )));

    for (i, good) in GoodType::all().iter().enumerate() {
        let buy_p = game.buy_price(*good);
        let sell_p = game.sell_price(*good);
        let have = game.cargo_count_of(*good);
        let key = (i + 1).to_string();
        market_items.push(Line::from(vec![
            Span::styled(format!("[{}]  ", key), Style::default().fg(Palette::GOLD)),
            Span::raw(format!("{:18}", good.name())),
            Span::styled(format!("  {:>4}  ", buy_p), Style::default().fg(Palette::GREEN)),
            Span::styled(format!("  {:>4}  ", sell_p), Style::default().fg(Palette::DIM)),
            Span::styled(format!("  {:>2}", have), Style::default().fg(Palette::WHITE)),
        ]));
    }

    let market = Paragraph::new(market_items)
        .block(block_simple("Market"))
        .wrap(Wrap { trim: false });

    frame.render_widget(market, chunks[1]);

    // ── Cargo ──
    let mut cargo_lines = Vec::new();
    if game.cargo.is_empty() {
        cargo_lines.push(Line::from(Span::styled("Your cargo hold is empty.", Style::default().fg(Palette::DIM))));
    } else {
        for (i, slot) in game.cargo.iter().enumerate() {
            let sell_price = game.sell_price(slot.0);
            let town_price = game.buy_price(slot.0);
            let profit = if sell_price > town_price { "📈" } else { "📉" };
            cargo_lines.push(Line::from(vec![
                Span::styled(format!("[s{}] ", i + 1), Style::default().fg(Palette::RED)),
                Span::raw(format!("{} — sell here: {} silver {} ", slot.0.short_name(), sell_price, profit)),
            ]));
        }
    }
    let cargo_p = Paragraph::new(cargo_lines)
        .block(block_simple("Cargo (press s + number to sell)"))
        .wrap(Wrap { trim: false });
    frame.render_widget(cargo_p, chunks[2]);

    // ── Actions ──
    let actions = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("[1-5]", Style::default().fg(Palette::GOLD)),
            Span::raw(" Buy goods  |  "),
            Span::styled("[s1-s5]", Style::default().fg(Palette::RED)),
            Span::raw(" Sell cargo slot  |  "),
            Span::styled("[R]", Style::default().fg(Palette::CYAN)),
            Span::raw(" Rest  |  "),
        ]),
        Line::from(vec![
            Span::styled("[D]", Style::default().fg(Palette::GREEN)),
            Span::raw(" Depart for next town  |  "),
            Span::styled("[Q]", Style::default().fg(Palette::RED)),
            Span::raw(" Quit"),
        ]),
    ])
    .block(block_simple("Actions"))
    .alignment(Alignment::Center);

    frame.render_widget(actions, chunks[3]);
}

// ── Travel Setup Screen ─────────────────────────────────────────────────────

fn render_travel_setup(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    let town = &TOWNS[game.current_town];
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(3),
            Constraint::Length(8),
        ])
        .margin(3)
        .split(area);

    // Header
    let header = format!(
        "Travel to {} ({}) — {} days away",
        TOWNS[game.current_town + 1].name,
        TOWNS[game.current_town + 1].chinese,
        town.distance,
    );
    let header_p = Paragraph::new(header)
        .block(block_default("Prepare the Caravan"))
        .alignment(Alignment::Center)
        .style(Style::default().fg(Palette::GOLD).add_modifier(Modifier::BOLD));
    frame.render_widget(header_p, chunks[0]);

    // Setup options
    let mut lines = Vec::new();

    // Step indicator
    let step_text = match game.setup_step {
        0 => "Step 1/3: Choose your pace",
        1 => "Step 2/3: Choose rations",
        2 => "Step 3/3: Choose scouts",
        3 => "Review and confirm",
        _ => "",
    };
    lines.push(Line::from(Span::styled(step_text, Style::default().fg(Palette::CYAN))));
    lines.push(Line::from(Span::raw("")));

    // Speed
    let speed_highlight = if game.setup_step == 0 { Palette::GOLD } else { Palette::DIM };
    lines.push(Line::from(Span::styled("Pace:", Style::default().fg(Palette::WHITE).add_modifier(Modifier::BOLD))));
    lines.push(Line::from(vec![
        Span::styled("  [1] Fast (2 days)     ", Style::default().fg(speed_highlight)),
        Span::styled("— wagon wear +15, event chance +10%", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_speed, Speed::Fast) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [2] Normal (3 days)   ", Style::default().fg(speed_highlight)),
        Span::styled("— standard wear and risk", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_speed, Speed::Normal) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [3] Careful (5 days)  ", Style::default().fg(speed_highlight)),
        Span::styled("— wagon wear +2, event chance -10%", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_speed, Speed::Careful) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(Span::raw("")));

    // Rations
    let rat_highlight = if game.setup_step == 1 { Palette::GOLD } else { Palette::DIM };
    lines.push(Line::from(Span::styled("Rations:", Style::default().fg(Palette::WHITE).add_modifier(Modifier::BOLD))));
    lines.push(Line::from(vec![
        Span::styled("  [4] Generous  ", Style::default().fg(rat_highlight)),
        Span::styled("— 2 supplies/day, morale +5", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_rations, Rations::Generous) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [5] Standard  ", Style::default().fg(rat_highlight)),
        Span::styled("— 1 supply/day, no morale change", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_rations, Rations::Standard) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [6] Frugal    ", Style::default().fg(rat_highlight)),
        Span::styled("— 0.5 supplies/day, morale -10", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_rations, Rations::Frugal) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(Span::raw("")));

    // Scouts
    let scout_highlight = if game.setup_step == 2 { Palette::GOLD } else { Palette::DIM };
    lines.push(Line::from(Span::styled("Scouts:", Style::default().fg(Palette::WHITE).add_modifier(Modifier::BOLD))));
    lines.push(Line::from(vec![
        Span::styled("  [7] Ahead  ", Style::default().fg(scout_highlight)),
        Span::styled("— ambush chance halved", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_scouts, Scouts::Ahead) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [8] Flank  ", Style::default().fg(scout_highlight)),
        Span::styled("— standard", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_scouts, Scouts::Flank) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [9] None   ", Style::default().fg(scout_highlight)),
        Span::styled("— ambush chance doubled", Style::default().fg(Palette::DIM)),
        if matches!(game.chosen_scouts, Scouts::None) { Span::styled(" ← selected", Style::default().fg(Palette::GREEN)) } else { Span::raw("") },
    ]));

    let setup_p = Paragraph::new(lines).block(block_simple("")).wrap(Wrap { trim: false });
    frame.render_widget(setup_p, chunks[1]);

    // Bottom actions
    let actions = if game.setup_step >= 3 {
        Text::from(vec![
            Line::from(vec![
                Span::styled("[Enter]", Style::default().fg(Palette::GREEN)),
                Span::raw(" Depart!  |  "),
                Span::styled("[B]", Style::default().fg(Palette::GOLD)),
                Span::raw(" Back  |  "),
                Span::styled("[Q]", Style::default().fg(Palette::RED)),
                Span::raw(" Quit"),
            ]),
        ])
    } else {
        Text::from(vec![
            Line::from(vec![
                Span::styled("[B]", Style::default().fg(Palette::GOLD)),
                Span::raw(" Back to town"),
            ]),
        ])
    };
    let actions_p = Paragraph::new(actions)
        .block(block_simple(""))
        .alignment(Alignment::Center);
    frame.render_widget(actions_p, chunks[2]);
}

// ── Travel Leg Screen ───────────────────────────────────────────────────────

fn render_travel_leg(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Min(4),
        ])
        .margin(4)
        .split(area);

    let from = TOWNS[game.current_town].name;
    let to = if game.current_town + 1 < TOWNS.len() {
        TOWNS[game.current_town + 1].name
    } else {
        "???"
    };

    let header = format!("On the Road: {} → {}", from, to);
    let header_p = Paragraph::new(header)
        .block(block_default("🚚 Traveling"))
        .alignment(Alignment::Center)
        .style(Style::default().fg(Palette::GOLD).add_modifier(Modifier::BOLD));
    frame.render_widget(header_p, chunks[0]);

    // Progress
    let progress_bar = Gauge::default()
        .block(Block::default().borders(Borders::NONE))
        .gauge_style(
            Style::default()
                .fg(Palette::GREEN)
                .bg(Color::Rgb(30, 40, 30)),
        )
        .ratio((game.travel_tick as f64) / 3.0)
        .label(format!("Traveling... {} days", game.leg_days));
    frame.render_widget(progress_bar, chunks[1]);

    // Leg summary
    let mut lines = vec![Line::from(Span::styled("This leg:", Style::default().fg(Palette::WHITE).add_modifier(Modifier::BOLD)))];
    lines.push(Line::from(vec![
        Span::styled(format!("  Duration: {} days", game.leg_days), Style::default().fg(Palette::TEXT)),
    ]));
    lines.push(Line::from(vec![
        Span::styled(format!("  Supplies used: {}", game.leg_supplies_used), Style::default().fg(Palette::TEXT)),
    ]));
    lines.push(Line::from(vec![
        Span::styled(format!("  Wagon wear: -{}%", game.leg_wagon_damage), Style::default().fg(Palette::TEXT)),
    ]));
    let morale_str = if game.leg_morale_change >= 0 {
        format!("  Morale change: +{}", game.leg_morale_change)
    } else {
        format!("  Morale change: {}", game.leg_morale_change)
    };
    lines.push(Line::from(Span::styled(morale_str, Style::default().fg(Palette::TEXT))));

    let summary_p = Paragraph::new(lines)
        .block(block_simple("Journey Log"))
        .wrap(Wrap { trim: false });
    frame.render_widget(summary_p, chunks[2]);
}

// ── Event Screen ────────────────────────────────────────────────────────────

fn render_event(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .margin(3)
        .split(area);

    if let Some(event) = &game.current_event {
        // Title
        let title_p = Paragraph::new(event.title)
            .block(block_default("⚡ Encounter"))
            .alignment(Alignment::Center)
            .style(Style::default().fg(Palette::RED).add_modifier(Modifier::BOLD));
        frame.render_widget(title_p, chunks[0]);

        // Description + choices
        let mut lines = vec![
            Line::from(Span::styled(&event.setup_text, Style::default().fg(Palette::TEXT))),
            Line::from(Span::raw("")),
            Line::from(Span::styled("What do you do?", Style::default().fg(Palette::CYAN).add_modifier(Modifier::BOLD))),
        ];
        for choice in &event.choices {
            lines.push(Line::from(vec![
                Span::styled(format!("[{}] ", choice.key), Style::default().fg(Palette::GOLD)),
                Span::raw(&choice.label),
            ]));
        }
        let event_p = Paragraph::new(lines)
            .block(block_simple(""))
            .wrap(Wrap { trim: false });
        frame.render_widget(event_p, chunks[1]);

        // Prompt
        let prompt = Paragraph::new("[1/2/3] Choose  |  [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Palette::AMBER));
        frame.render_widget(prompt, chunks[2]);
    }
}

// ── Game Over Screen ────────────────────────────────────────────────────────

fn render_game_over(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let bg = Block::default().style(Style::default().bg(Palette::BG));
    frame.render_widget(bg, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(5),
            Constraint::Length(4),
        ])
        .margin(4)
        .split(area);

    let title = if game.did_win {
        "✦  JOURNEY COMPLETE  ✦"
    } else {
        "✧  JOURNEY ENDED  ✧"
    };
    let title_color = if game.did_win { Palette::GOLD } else { Palette::RED };

    let title_p = Paragraph::new(title)
        .block(block_default(""))
        .alignment(Alignment::Center)
        .style(Style::default().fg(title_color).add_modifier(Modifier::BOLD));
    frame.render_widget(title_p, chunks[0]);

    let msg_p = Paragraph::new(game.final_message.as_str())
        .block(block_simple(""))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: false });
    frame.render_widget(msg_p, chunks[1]);

    let prompt = Paragraph::new("[ Enter ] to play again  |  [ Q ] to quit")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Palette::AMBER));
    frame.render_widget(prompt, chunks[2]);
}
