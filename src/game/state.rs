use crate::game::{position::Position, size::Size};
use rand::random_range;

#[derive(Debug, Default)]
pub struct GameState {
    pub mode: GameMode,
    last_mode: GameMode,
    pub offset: Position,   // The start position of the playfield in the terminal
    pub size: Size,         // The size of the playfield in the terminal
    pub snake_head: Position,
    pub snake_tail: Vec<Position>,
    pub fruit: Position,
    last_dir_x: i16,
    last_dir_y: i16,
    pub score: usize,
}

impl GameState {

    pub fn new(term_size: Size) -> GameState {
        let h = term_size.height - 4;
        let w = ((h as f32 * 2.5).floor()) as u16;
        let offs = pos!((term_size.width - w) / 2, (term_size.height - h) / 2);
        GameState {
            offset: offs,
            size: Size { width: w, height: h },
            snake_head: Position { x: w / 2 + offs.x, y: h / 2 + offs.y },
            snake_tail: Vec::new(),
            fruit: Position { x: random_range(1..w) + offs.x, y: random_range(1..h) + offs.y },
            ..Default::default()
        }
    }

    pub fn resize(&mut self, term_size: Size) {
        let h = term_size.height - 4;
        let w = h * 3;
        if self.mode != GameMode::Start {
            self.mode = GameMode::Paused;
        }
        self.offset = pos!((term_size.width - w) / 2, (term_size.height - h) / 2);
        self.size = size!(w, h);
    }

    pub fn start(&mut self) {
        self.mode = GameMode::Running;
        self.snake_head = pos!(self.size.width / 2 + self.offset.x, self.size.height / 2 + self.offset.y);
        self.snake_tail.clear();
        self.fruit = pos!(random_range(1..self.size.width) + self.offset.x, random_range(1..self.size.height) + self.offset.y);
        self.score = 0;
    }

    pub fn pause(&mut self) {
        if self.mode == GameMode::Paused {
            self.mode = self.last_mode;
        } else if self.mode == GameMode::Running {
            self.last_mode = GameMode::Running;
            self.mode = GameMode::Paused;
        }
    }

    pub fn update(&mut self, dir: Direction) -> bool {
        if self.mode != GameMode::Running {
            return false;
        }
        match dir {
            Direction::Down => {
                self.last_dir_x = 0;
                self.last_dir_y = 1;
            },
            Direction::Left => {
                self.last_dir_x = -1;
                self.last_dir_y = 0;
            }
            Direction::Right => {
                self.last_dir_x = 1;
                self.last_dir_y = 0;
            }
            Direction::Up => {
                self.last_dir_x = 0;
                self.last_dir_y = -1;
            }
            _ => {}
        }
        // Move snakes head
        self.snake_head.x = (self.snake_head.x as i16 + self.last_dir_x) as u16;
        self.snake_head.y = (self.snake_head.y as i16 + self.last_dir_y) as u16;
        // Move snakes tail
        if !self.snake_tail.is_empty() {
            let mut prev_pos = self.snake_tail[0];
            self.snake_tail[0] = pos!(
                (self.snake_head.x as i16 + (-self.last_dir_x)) as u16,
                (self.snake_head.y as i16 + (-self.last_dir_y)) as u16
            );
            for i in 1..self.snake_tail.len() {
                std::mem::swap(&mut prev_pos, &mut self.snake_tail[i]);
            }
        }
        // Check if snake hits the border
        if !self.is_inside() {
            self.mode = GameMode::GameOver;
            return true;
        }
        // Check for collision with the tail
        for part in &self.snake_tail {
            if part == &self.snake_head {
                self.mode = GameMode::GameOver;
                return true;
            }
        }
        // Check if the snake eats the apple
        if self.snake_head == self.fruit {
            self.snake_tail.push(Position::default());
            self.fruit = pos!(random_range(1..self.size.width) + self.offset.x, random_range(1..self.size.height) + self.offset.y);
            self.score += 10;
        }
        false
    }

    fn is_inside(&self) -> bool {
        self.snake_head.x > self.offset.x &&
        self.snake_head.x < self.offset.x + self.size.width &&
        self.snake_head.y > self.offset.y &&
        self.snake_head.y < self.offset.y + self.size.height
    }

}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GameMode {
    GameOver,
    Paused,
    Running,
    #[default]
    Start,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Direction {
    Down,
    Left,
    #[default]
    None,
    Right,
    Up,
}
