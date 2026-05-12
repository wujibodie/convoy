mod game;
mod ui;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use game::{Game, GamePhase, GoodType, Scouts, Speed, Rations};
use ratatui::Terminal;
use std::io::{self, stdout};

fn main() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    stdout.execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(ratatui::backend::CrosstermBackend::new(stdout))?;

    let result = run_game(&mut terminal);

    // Cleanup terminal
    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

fn run_game(terminal: &mut Terminal<ratatui::backend::CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut game = Game::new();
    let mut refresh = true;

    loop {
        if refresh {
            terminal.draw(|f| ui::render(f, &game))?;
            refresh = false;
        }

        if !event::poll(std::time::Duration::from_millis(50))? {
            // Auto-redraw during travel leg animation
            if game.phase == GamePhase::TravelLeg {
                let still_traveling = game.travel_step();
                refresh = true;
                if !still_traveling && game.phase != GamePhase::Event && game.phase != GamePhase::GameOver {
                    // Arrived at next town
                    refresh = true;
                } else if game.phase == GamePhase::Event {
                    refresh = true;
                } else if game.phase == GamePhase::GameOver {
                    refresh = true;
                }
            }
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match game.phase {
                GamePhase::Title => handle_title_input(&mut game, key.code, terminal)?,
                GamePhase::Town => handle_town_input(&mut game, key.code)?,
                GamePhase::TravelSetup => handle_travel_setup_input(&mut game, key.code)?,
                GamePhase::TravelLeg => { /* auto-advances via poll */ }
                GamePhase::Event => handle_event_input(&mut game, key.code)?,
                GamePhase::GameOver => handle_gameover_input(&mut game, key.code, terminal)?,
            }
            refresh = true;
        }
    }
}

fn handle_title_input(
    game: &mut Game,
    key: KeyCode,
    terminal: &mut Terminal<ratatui::backend::CrosstermBackend<io::Stdout>>,
) -> io::Result<()> {
    match key {
        KeyCode::Enter => {
            game.generate_prices();
            game.phase = GamePhase::Town;
        }
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            terminal.clear()?;
            std::process::exit(0);
        }
        _ => {}
    }
    Ok(())
}

fn handle_town_input(game: &mut Game, key: KeyCode) -> io::Result<()> {
    // Handle two-key sell sequence: s then digit
    if game.sell_pending {
        game.sell_pending = false;
        match key {
            KeyCode::Char('1') => try_sell(game, 0),
            KeyCode::Char('2') => try_sell(game, 1),
            KeyCode::Char('3') => try_sell(game, 2),
            KeyCode::Char('4') => try_sell(game, 3),
            KeyCode::Char('5') => try_sell(game, 4),
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                terminal_clean_exit();
            }
            _ => {}
        }
        return Ok(());
    }

    match key {
        // Buy goods
        KeyCode::Char('1') => try_buy(game, GoodType::Silk),
        KeyCode::Char('2') => try_buy(game, GoodType::Tea),
        KeyCode::Char('3') => try_buy(game, GoodType::Rice),
        KeyCode::Char('4') => try_buy(game, GoodType::Salt),
        KeyCode::Char('5') => try_buy(game, GoodType::Pepper),
        // Sell mode — next digit picks cargo slot
        KeyCode::Char('s') => {
            game.sell_pending = true;
        }
        KeyCode::Char('R') | KeyCode::Char('r') => {
            let msg = game.rest();
            game.log_messages.push(msg);
        }
        KeyCode::Char('D') | KeyCode::Char('d') => {
            if game.current_town < crate::game::TOWNS.len() - 1 {
                game.log_messages.clear();
                game.start_travel_setup();
            }
        }
        KeyCode::Char('Q') | KeyCode::Char('q') => {
            terminal_clean_exit();
        }
        _ => {}
    }
    Ok(())
}

fn try_buy(game: &mut Game, good: GoodType) {
    match game.buy_good(good) {
        Ok(msg) => game.log_messages.push(msg),
        Err(e) => game.log_messages.push(e),
    }
    // Keep last 3 messages
    if game.log_messages.len() > 3 {
        game.log_messages.remove(0);
    }
}

fn try_sell(game: &mut Game, idx: usize) {
    match game.sell_good(idx) {
        Ok(msg) => game.log_messages.push(msg),
        Err(e) => game.log_messages.push(e),
    }
    if game.log_messages.len() > 3 {
        game.log_messages.remove(0);
    }
}

fn handle_travel_setup_input(game: &mut Game, key: KeyCode) -> io::Result<()> {
    match key {
        // Speed selection (step 0)
        KeyCode::Char('1') if game.setup_step == 0 => game.set_speed(Speed::Fast),
        KeyCode::Char('2') if game.setup_step == 0 => game.set_speed(Speed::Normal),
        KeyCode::Char('3') if game.setup_step == 0 => game.set_speed(Speed::Careful),
        // Rations selection (step 1)
        KeyCode::Char('4') if game.setup_step == 1 => game.set_rations(Rations::Generous),
        KeyCode::Char('5') if game.setup_step == 1 => game.set_rations(Rations::Standard),
        KeyCode::Char('6') if game.setup_step == 1 => game.set_rations(Rations::Frugal),
        // Scouts selection (step 2)
        KeyCode::Char('7') if game.setup_step == 2 => game.set_scouts(Scouts::Ahead),
        KeyCode::Char('8') if game.setup_step == 2 => game.set_scouts(Scouts::Flank),
        KeyCode::Char('9') if game.setup_step == 2 => game.set_scouts(Scouts::None),
        // Confirm (all steps done)
        KeyCode::Enter if game.setup_step >= 3 => {
            game.confirm_travel();
        }
        // Back
        KeyCode::Char('b') | KeyCode::Char('B') => {
            if game.setup_step == 0 {
                game.phase = GamePhase::Town;
                game.generate_prices();
            } else {
                game.go_back_setup();
            }
        }
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            terminal_clean_exit();
        }
        _ => {}
    }
    Ok(())
}

fn handle_event_input(game: &mut Game, key: KeyCode) -> io::Result<()> {
    if let Some(event) = &game.current_event {
        match key {
            KeyCode::Char('1') if event.choices.len() >= 1 => {
                game.resolve_event(0);
            }
            KeyCode::Char('2') if event.choices.len() >= 2 => {
                game.resolve_event(1);
            }
            KeyCode::Char('3') if event.choices.len() >= 3 => {
                game.resolve_event(2);
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                terminal_clean_exit();
            }
            _ => {}
        }
    }
    Ok(())
}

fn handle_gameover_input(
    game: &mut Game,
    key: KeyCode,
    terminal: &mut Terminal<ratatui::backend::CrosstermBackend<io::Stdout>>,
) -> io::Result<()> {
    match key {
        KeyCode::Enter => {
            *game = Game::new();
        }
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            terminal.clear()?;
            std::process::exit(0);
        }
        _ => {}
    }
    Ok(())
}

fn terminal_clean_exit() -> ! {
    disable_raw_mode().ok();
    let mut stdout = stdout();
    stdout.execute(LeaveAlternateScreen).ok();
    std::process::exit(0);
}
