#[macro_use]
mod position;
#[macro_use]
mod size;
mod state;
mod terminal;

use crate::game::state::{Direction, GameState};
use crossterm::{event::{self, Event, KeyCode, KeyModifiers}};

pub const TITLE: &str = "SNAKE";
//pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run() -> Result<(), i32> {
    let mut term = crate::game::terminal::TerminalView::new();
    let mut state = GameState::new(term.size());
    // Enter the main loop
    let mut last_direction = Direction::None;
    loop {
        // Switch the refresh rate depending to the movement
        let refresh_rate = if last_direction == Direction::Down || last_direction == Direction::Up {
            100
        } else {
            80
        };
        // Store the direction if user wants to move
        let mut direction = Direction::None;
        // Get the user input
        if event::poll(std::time::Duration::from_millis(refresh_rate)).unwrap_or(false) {
            // It's guaranteed that the `read()` won't block when the `poll()` function returns `true`
            if let Ok(event) = event::read() {
                match event {
                    //
                    // Handle key events
                    //
                    Event::Key(key) => {

                        //
                        // Check the modifier Control, hold by user
                        //
                        if key.modifiers == KeyModifiers::CONTROL {
                            match key.code {
                                //
                                // New Game
                                //
                                KeyCode::Char('n') => {
                                    state.start();
                                }
                                //
                                // Pause
                                //
                                KeyCode::Char('p') => {
                                    state.pause();
                                }
                                //
                                // Quit
                                //
                                KeyCode::Char('q') => {
                                    break;
                                }
                                //
                                // Unused KeyCode
                                //
                                _ => {}
                            }
                        }

                        //
                        // Without modifiers, process the key normally
                        //
                        match key.code {
                            //
                            // Movement
                            //
                            KeyCode::Up | KeyCode::Char('w') => {
                                direction = Direction::Up;
                            }
                            KeyCode::Down | KeyCode::Char('s') => {
                                direction = Direction::Down;
                            }
                            KeyCode::Left | KeyCode::Char('a') => {
                                direction = Direction::Left;
                            }
                            KeyCode::Right | KeyCode::Char('d') => {
                                direction = Direction::Right;
                            }
                            //
                            // Unused KeyCode
                            //
                            _ => {}
                        }
                    }
                    //
                    // Resize the viewport
                    //
                    Event::Resize(width, height) => {
                        term.resize(width, height);
                        state.resize(term.size());
                    }
                    _ => {},
                }
            }
        }
        state.update(direction);
        term.render(&state);
        if direction != Direction::None {
            last_direction = direction;
        }
    }
    term.quit();
    Ok(())
}
