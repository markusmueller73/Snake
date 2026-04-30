#![allow(dead_code)]

use crate::game::{TITLE, position::Position, size::Size, state::{GameMode, GameState}};
use crossterm::{
    ExecutableCommand,
    QueueableCommand,
    cursor,
    style::{self, Color, Colors},
    terminal::{self, ClearType}
};
use std::io::{Stdout, Write, stdout};

const USAGE_HINT_1: &str = "Press STRG + 'n' to start a new game or STRG + 'q' to quit.";
const USAGE_HINT_2: &str = "Use 'wasd' or Cursor-Keys to steer the snake or press STRG + 'p' to pause the game.";
const GAME_OVER: &str = "G A M E   O V E R";

pub struct TerminalView {
    stdout: Stdout,
    size: Size,
}

impl TerminalView {

    /// Creates a new `TerminalView` instance with default settings.
    pub fn new() -> TerminalView {
        let mut tv = TerminalView {
            stdout: stdout(),
            size: Size::default(),
        };
        if terminal::enable_raw_mode().is_err() {
            eprintln!("{}: Error, can't enable terminal raw mode.", TITLE);
            std::process::exit(1);
        }
        if tv.stdout.execute(terminal::EnterAlternateScreen).is_err() {
            eprintln!("{}: Error, can't enter alternate screen.", TITLE);
            terminal::disable_raw_mode().unwrap();
            std::process::exit(2);
        }
        tv.size = tv.terminal_size();
        tv.stdout.execute(cursor::Hide).unwrap();
        tv
    }

    pub fn quit(&mut self) {
        self.stdout.execute(cursor::Show).unwrap();
        if self.stdout.execute(terminal::LeaveAlternateScreen).is_err() {
            eprintln!("{}: Error, can't leave alternate screen.", TITLE);
            std::process::exit(2);
        }
        if terminal::disable_raw_mode().is_err() {
            eprintln!("{}: Error, can't disable terminal raw mode.", TITLE);
            std::process::exit(1);
        }
    }

    fn terminal_size(&self) -> Size {
        let (w,h) = crossterm::terminal::size().unwrap_or((80, 25));
        Size{ width: w, height: h }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.size = size!(width, height);
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn render(&mut self, game_state: &GameState) {
        self.use_colors(Colors::new(Color::White, Color::Black));
        self.clear_screen();
        self.draw_titlebar();
        self.draw_playfield(game_state);
        self.draw_hint_text(&game_state.mode, game_state.score);
        self.flush();
    }

    fn draw_titlebar(&mut self) {
        let x = (self.size.width - TITLE.len() as u16) / 2;
        self.use_colors(Colors::new(Color::Blue, Color::Grey));
        self.clear_line(0);
        self.print_at(pos!(x, 0), TITLE);
    }

    fn draw_playfield(&mut self, state: &GameState) {
        for y in state.offset.y..=state.offset.y + state.size.height {
            for x in state.offset.x..=state.offset.x + state.size.width {
                if x == state.offset.x || x == state.offset.x + state.size.width {
                    self.use_colors(Colors::new(Color::White, Color::Black));
                    self.print_at(pos!(x, y), "║");
                }
                if y == state.offset.y || y == state.offset.y + state.size.height {
                    self.use_colors(Colors::new(Color::White, Color::Black));
                    self.print_at(pos!(x, y), "═");
                }
                if y == state.snake_head.y && x == state.snake_head.x {
                    self.use_colors(Colors::new(Color::Yellow, Color::Black));
                    self.print_at(pos!(x, y), "◉");

                }
                if y == state.fruit.y && x == state.fruit.x {
                    self.use_colors(Colors::new(Color::Green, Color::Black));
                    self.print_at(pos!(x, y), "🍏");
                }
                for part in &state.snake_tail {
                    if y == part.y && x == part.x {
                        self.use_colors(Colors::new(Color::Yellow, Color::Black));
                        self.print_at(pos!(x, y), "○");
                    }
                }
            }
        }
        self.use_colors(Colors::new(Color::White, Color::Black));
        self.print_at(pos!(state.offset.x, state.offset.y), "╔");
        self.print_at(pos!(state.offset.x + state.size.width, state.offset.y), "╗");
        self.print_at(pos!(state.offset.x + state.size.width, state.offset.y + state.size.height), "╝");
        self.print_at(pos!(state.offset.x, state.offset.y + state.size.height), "╚");
    }

    fn draw_hint_text(&mut self, game_mode: &GameMode, score: usize) {
        if game_mode == &GameMode::Start {
            // Print status text at game start
            let x = (self.size.width - USAGE_HINT_1.len() as u16) / 2;
            self.print_at(pos!(x, self.size.height - 1), USAGE_HINT_1);
        } else if game_mode == &GameMode::Running || game_mode == &GameMode::Paused {
            // Print status text during game
            let x = (self.size.width - USAGE_HINT_2.len() as u16) / 2;
            self.print_at(pos!(x, self.size.height - 1), USAGE_HINT_2);
        } else if game_mode == &GameMode::GameOver {
            // Print the game over message
            let x = (self.size.width - GAME_OVER.len() as u16) / 2;
            let y = self.size().height / 2 - 1;
            self.use_fg_color(Color::Red);
            self.print_at(pos!(x, y), GAME_OVER);
            // Print the scores
            let score_text = format!("Your score: {}!", score);
            let x = (self.size.width - score_text.len() as u16) / 2;
            let y = self.size().height / 2 + 1;
            self.use_colors(Colors::new(Color::White, Color::Black));
            self.print_at(pos!(x, y), &score_text);
            // Print the status message to start new game
            let x = (self.size.width - USAGE_HINT_1.len() as u16) / 2;
            self.print_at(pos!(x, self.size.height - 1), USAGE_HINT_1);
        }
    }

    fn flush(&mut self) {
        self.stdout.flush().unwrap();
    }

    fn clear_screen(&mut self) {
        self.stdout.queue(terminal::Clear(ClearType::All)).unwrap();
    }

    fn clear_line(&mut self, line: u16) {
        self.move_to(pos!(0, line));
        self.stdout.queue(terminal::Clear(ClearType::CurrentLine)).unwrap();
    }

    fn move_to(&mut self, at: Position) {
        self.stdout.queue(cursor::MoveTo(at.x, at.y)).unwrap();
    }

    fn print(&mut self, text: &str) {
        self.stdout.queue(style::Print(text)).unwrap();
    }

    fn print_at(&mut self, at: Position, text: &str) {
        self.move_to(at);
        self.print(text);
    }

    fn use_colors(&mut self, colors: style::Colors) {
        self.stdout.queue(style::SetColors(colors)).unwrap();
    }

    fn use_fg_color(&mut self, color: style::Color) {
        self.stdout.queue(style::SetForegroundColor(color)).unwrap();
    }

    fn use_bg_color(&mut self, color: style::Color) {
        self.stdout.queue(style::SetBackgroundColor(color)).unwrap();
    }

}
