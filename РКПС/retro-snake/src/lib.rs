mod vm;

use std::cell::RefCell;
use std::collections::VecDeque;
use vm::{Host, Op};

pub const SIZE: i32 = 16;
pub const TICK_MS: u64 = 135;
const SCRIPT: &str = include_str!("../rules/snake.vm");
type Point = (i32, i32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Phase {
    Playing = 0,
    Lost = 1,
    Won = 2,
}

#[derive(Debug)]
struct Board {
    snake: VecDeque<Point>,
    fruit: Option<Point>,
    score: i32,
    heading: i32,
    requested: i32,
    phase: Phase,
    rng: u32,
}

impl Host for Board {
    fn read(&self, op: Op) -> i32 {
        match op {
            Op::Requested => self.requested,
            Op::Heading => self.heading,
            Op::HeadX => self.snake[0].0,
            Op::HeadY => self.snake[0].1,
            Op::Size => SIZE,
            _ => unreachable!(),
        }
    }

    fn turn(&mut self, direction: i32) {
        self.heading = direction;
    }
    fn fruit_at(&self, x: i32, y: i32) -> bool {
        self.fruit == Some((x, y))
    }

    fn blocked(&self, x: i32, y: i32, grow: bool) -> bool {
        let occupied = self.snake.len() - usize::from(!grow);
        self.snake
            .iter()
            .take(occupied)
            .any(|&point| point == (x, y))
    }

    fn advance(&mut self, x: i32, y: i32, grow: bool) {
        if !grow {
            self.snake.pop_back();
        }
        self.snake.push_front((x, y));
    }

    fn score(&mut self) {
        self.score += 1;
    }

    fn spawn(&mut self) -> bool {
        let free: Vec<_> = (0..SIZE)
            .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
            .filter(|point| !self.snake.contains(point))
            .collect();
        self.fruit = if free.is_empty() {
            None
        } else {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            Some(free[(self.rng % free.len() as u32) as usize])
        };
        self.fruit.is_none()
    }

    fn finish(&mut self, won: bool) {
        self.phase = if won { Phase::Won } else { Phase::Lost };
    }
}

pub struct Game {
    board: Board,
    program: Vec<Op>,
}

impl Game {
    pub fn new(seed: u32) -> Self {
        let mut board = Board {
            snake: VecDeque::from([(7, 8), (6, 8), (5, 8)]),
            fruit: None,
            score: 0,
            heading: 1,
            requested: 1,
            phase: Phase::Playing,
            rng: if seed == 0 { 1 } else { seed },
        };
        board.spawn();
        Self {
            board,
            program: vm::assemble(SCRIPT).expect("invalid bundled rules"),
        }
    }

    /// Direction indices: up, right, down, left. Other values keep the heading.
    pub fn tick(&mut self, direction: i32) {
        if self.board.phase != Phase::Playing {
            return;
        }
        self.board.requested = if (0..4).contains(&direction) {
            direction
        } else {
            self.board.heading
        };
        vm::execute(&self.program, &mut self.board).expect("bundled rules failed");
    }

    pub fn score(&self) -> i32 {
        self.board.score
    }
    pub fn phase(&self) -> Phase {
        self.board.phase
    }

    /// 0 empty, 1 body, 2 head, 3 fruit.
    pub fn tile(&self, x: i32, y: i32) -> i32 {
        let point = (x, y);
        if self.board.snake.front() == Some(&point) {
            2
        } else if self.board.snake.contains(&point) {
            1
        } else if self.board.fruit == Some(point) {
            3
        } else {
            0
        }
    }
}

thread_local! {
    static INSTANCE: RefCell<Game> = RefCell::new(Game::new(1));
}

#[no_mangle]
pub extern "C" fn snake_reset(seed: u32) {
    INSTANCE.with(|game| *game.borrow_mut() = Game::new(seed));
}
#[no_mangle]
pub extern "C" fn snake_tick(direction: i32) {
    INSTANCE.with(|game| game.borrow_mut().tick(direction));
}
#[no_mangle]
pub extern "C" fn snake_tile(x: i32, y: i32) -> i32 {
    INSTANCE.with(|game| game.borrow().tile(x, y))
}
#[no_mangle]
pub extern "C" fn snake_score() -> i32 {
    INSTANCE.with(|game| game.borrow().score())
}
#[no_mangle]
pub extern "C" fn snake_phase() -> i32 {
    INSTANCE.with(|game| game.borrow().phase() as i32)
}
#[no_mangle]
pub extern "C" fn snake_pointer_bits() -> u32 {
    usize::BITS
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn assembler_rejects_invalid_local_and_label() {
        assert!(vm::assemble("store 4").is_err());
        assert!(vm::assemble("jump_if nowhere").is_err());
    }

    #[test]
    fn vm_rejects_underflow_and_endless_code() {
        let mut game = Game::new(42);
        assert_eq!(
            vm::execute(&[Op::Add], &mut game.board),
            Err("stack underflow")
        );
        let code = vm::assemble("again:\npush 1\njump_if again").unwrap();
        assert_eq!(
            vm::execute(&code, &mut game.board),
            Err("instruction budget exceeded")
        );
    }

    #[test]
    fn eating_grows_and_scores() {
        let mut game = Game::new(42);
        game.board.fruit = Some((8, 8));
        game.tick(1);
        assert_eq!(game.score(), 1);
        assert_eq!(game.board.snake.len(), 4);
        assert!(!game.board.snake.contains(&game.board.fruit.unwrap()));
    }

    #[test]
    fn body_collision_and_vacating_tail() {
        let mut game = Game::new(42);
        game.board.snake = VecDeque::from([(3, 3), (3, 4), (4, 4), (4, 3)]);
        game.board.fruit = Some((0, 0));
        game.tick(1);
        assert_eq!(game.phase(), Phase::Playing);
        assert_eq!(game.tile(4, 3), 2);

        game.board.snake = VecDeque::from([(3, 3), (3, 4), (4, 4), (4, 3), (4, 2)]);
        game.tick(1);
        assert_eq!(game.phase(), Phase::Lost);
    }

    #[test]
    fn filling_the_board_wins() {
        let mut game = Game::new(42);
        game.board.snake = VecDeque::from([(7, 8)]);
        for y in 0..SIZE {
            for x in 0..SIZE {
                if ![(7, 8), (8, 8)].contains(&(x, y)) {
                    game.board.snake.push_back((x, y));
                }
            }
        }
        game.board.fruit = Some((8, 8));
        game.tick(1);
        assert_eq!(game.phase(), Phase::Won);
        assert_eq!(game.board.snake.len(), (SIZE * SIZE) as usize);
        assert_eq!(game.board.fruit, None);
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use std::ffi::c_void;

    // Static JNI methods use two leading opaque pointers: JNIEnv* and jclass.
    // The adapters use only primitive arguments and do not dereference either.
    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativeReset(
        _: *mut c_void,
        _: *mut c_void,
        seed: i32,
    ) {
        snake_reset(seed as u32);
    }

    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativeTick(
        _: *mut c_void,
        _: *mut c_void,
        direction: i32,
    ) {
        snake_tick(direction);
    }

    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativeTile(
        _: *mut c_void,
        _: *mut c_void,
        x: i32,
        y: i32,
    ) -> i32 {
        snake_tile(x, y)
    }

    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativeScore(
        _: *mut c_void,
        _: *mut c_void,
    ) -> i32 {
        snake_score()
    }

    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativePhase(
        _: *mut c_void,
        _: *mut c_void,
    ) -> i32 {
        snake_phase()
    }

    #[no_mangle]
    extern "system" fn Java_dev_retrosnake_game_MainActivity_nativePointerBits(
        _: *mut c_void,
        _: *mut c_void,
    ) -> i32 {
        snake_pointer_bits() as i32
    }
}
