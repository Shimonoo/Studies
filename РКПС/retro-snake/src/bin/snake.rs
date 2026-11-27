use retro_snake::{Game, Phase, SIZE, TICK_MS};
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Terminal(String);
impl Terminal {
    fn raw() -> io::Result<Self> {
        let saved = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .output()?;
        if !saved.status.success() {
            return Err(io::Error::other("stty -g failed"));
        }
        let settings = String::from_utf8_lossy(&saved.stdout).trim().to_owned();
        let status = Command::new("stty").args(["raw", "-echo"]).status()?;
        if !status.success() {
            return Err(io::Error::other("stty raw failed"));
        }
        let terminal = Self(settings);
        print!("\x1b[?1049h\x1b[?25l");
        io::stdout().flush()?;
        Ok(terminal)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = Command::new("stty").arg(&self.0).status();
        print!("\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}

enum Key {
    Direction(i32),
    Restart,
    Pause,
    Quit,
}

fn input() -> mpsc::Receiver<Key> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut stream = io::stdin().lock();
        let mut byte = [0];
        let mut escape = 0;
        while stream.read_exact(&mut byte).is_ok() {
            let key = match (escape, byte[0]) {
                (_, 3 | b'q' | b'Q') => Some(Key::Quit),
                (_, 27) => {
                    escape = 1;
                    continue;
                }
                (1, b'[' | b'O') => {
                    escape = 2;
                    continue;
                }
                (2, b'A') | (0, b'w' | b'W') => Some(Key::Direction(0)),
                (2, b'C') | (0, b'd' | b'D') => Some(Key::Direction(1)),
                (2, b'B') | (0, b's' | b'S') => Some(Key::Direction(2)),
                (2, b'D') | (0, b'a' | b'A') => Some(Key::Direction(3)),
                (0, b' ' | b'r' | b'R') => Some(Key::Restart),
                (0, b'p' | b'P') => Some(Key::Pause),
                _ => None,
            };
            escape = 0;
            if let Some(key) = key {
                let quit = matches!(key, Key::Quit);
                if sender.send(key).is_err() || quit {
                    break;
                }
            }
        }
    });
    receiver
}

fn draw(game: &Game, paused: bool) -> io::Result<()> {
    let status = match game.phase() {
        Phase::Lost => "GAME OVER  /  Press Space",
        Phase::Won => "YOU WIN  /  Press Space",
        Phase::Playing if paused => "PAUSED  /  Press P",
        Phase::Playing => "PLAYING",
    };
    let mut screen = format!(
        "\x1b[H\x1b[2JRETRO SNAKE   |   SCORE {:03}   |   {} / {} BIT\r\n\r\n",
        game.score(),
        std::env::consts::ARCH,
        usize::BITS
    );
    for y in 0..SIZE {
        screen.push_str("│");
        for x in 0..SIZE {
            screen.push_str(match game.tile(x, y) {
                1 => "\x1b[48;5;70m  \x1b[0m",
                2 => "\x1b[48;5;155m  \x1b[0m",
                3 => "\x1b[48;5;203m  \x1b[0m",
                _ => "\x1b[48;5;234m  \x1b[0m",
            });
        }
        screen.push_str("│\r\n");
    }
    screen.push_str(&format!(
        "\r\n{status}\r\nArrows / WASD   P pause   Space restart   Q quit\r\n"
    ));
    let mut out = io::stdout().lock();
    out.write_all(screen.as_bytes())?;
    out.flush()
}

fn seed() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |time| time.as_nanos() as u32)
}

fn main() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--arch") {
        println!("{} / {}-bit", std::env::consts::ARCH, usize::BITS);
        return Ok(());
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("Run snake in an interactive terminal"));
    }
    let _terminal = Terminal::raw()?;
    let input = input();
    let interval = Duration::from_millis(TICK_MS);
    let mut next = Instant::now() + interval;
    let mut game = Game::new(seed());
    let mut paused = true;
    let mut direction = -1;
    draw(&game, paused)?;

    loop {
        match input.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Key::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            Ok(Key::Direction(value)) => direction = value,
            Ok(Key::Restart) => {
                game = Game::new(seed());
                direction = -1;
                paused = false;
                next = Instant::now() + interval;
                draw(&game, paused)?;
            }
            Ok(Key::Pause) if game.phase() == Phase::Playing => {
                paused = !paused;
                if paused {
                    direction = -1;
                }
                next = Instant::now() + interval;
                draw(&game, paused)?;
            }
            Ok(Key::Pause) | Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if Instant::now() >= next {
            next = Instant::now() + interval;
            if !paused && game.phase() == Phase::Playing {
                game.tick(direction);
                direction = -1;
                draw(&game, paused)?;
            }
        }
    }
}
