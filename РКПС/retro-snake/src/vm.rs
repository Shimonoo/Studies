use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Push(i32),
    Load(usize),
    Store(usize),
    Add,
    Sub,
    Eq,
    Lt,
    Or,
    Not,
    JumpIf(usize),
    Requested,
    Heading,
    Turn,
    HeadX,
    HeadY,
    Size,
    IsFruit,
    Blocked,
    Move,
    Score,
    Spawn,
    Lose,
    Win,
    Halt,
}

pub trait Host {
    fn read(&self, op: Op) -> i32;
    fn turn(&mut self, direction: i32);
    fn fruit_at(&self, x: i32, y: i32) -> bool;
    fn blocked(&self, x: i32, y: i32, grow: bool) -> bool;
    fn advance(&mut self, x: i32, y: i32, grow: bool);
    fn score(&mut self);
    fn spawn(&mut self) -> bool;
    fn finish(&mut self, won: bool);
}

pub fn assemble(source: &str) -> Result<Vec<Op>, String> {
    let mut labels = HashMap::new();
    let mut instructions = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let text = line.split('#').next().unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        if let Some(label) = text.strip_suffix(':') {
            if label.is_empty()
                || label.chars().any(char::is_whitespace)
                || labels.insert(label, instructions.len()).is_some()
            {
                return Err(format!("line {}: invalid or duplicate label", index + 1));
            }
        } else {
            instructions.push((index + 1, text));
        }
    }
    instructions
        .iter()
        .map(|&(line, text)| {
            let tokens: Vec<_> = text.split_whitespace().collect();
            let invalid = || format!("line {line}: invalid instruction: {text}");
            let op = match tokens.as_slice() {
                ["push", value] => Op::Push(value.parse().map_err(|_| invalid())?),
                [kind @ ("load" | "store"), value] => {
                    let slot: usize = value.parse().map_err(|_| invalid())?;
                    if slot >= 4 {
                        return Err(invalid());
                    }
                    if *kind == "load" {
                        Op::Load(slot)
                    } else {
                        Op::Store(slot)
                    }
                }
                ["jump_if", name] => {
                    let target = *labels.get(name).ok_or_else(invalid)?;
                    if target >= instructions.len() {
                        return Err(invalid());
                    }
                    Op::JumpIf(target)
                }
                ["add"] => Op::Add,
                ["sub"] => Op::Sub,
                ["eq"] => Op::Eq,
                ["lt"] => Op::Lt,
                ["or"] => Op::Or,
                ["not"] => Op::Not,
                ["requested"] => Op::Requested,
                ["heading"] => Op::Heading,
                ["turn"] => Op::Turn,
                ["head_x"] => Op::HeadX,
                ["head_y"] => Op::HeadY,
                ["size"] => Op::Size,
                ["is_fruit"] => Op::IsFruit,
                ["blocked"] => Op::Blocked,
                ["move"] => Op::Move,
                ["score"] => Op::Score,
                ["spawn"] => Op::Spawn,
                ["lose"] => Op::Lose,
                ["win"] => Op::Win,
                ["halt"] => Op::Halt,
                _ => return Err(invalid()),
            };
            Ok(op)
        })
        .collect()
}

fn pop(stack: &mut Vec<i32>) -> Result<i32, &'static str> {
    stack.pop().ok_or("stack underflow")
}

pub fn execute(program: &[Op], host: &mut impl Host) -> Result<(), &'static str> {
    let mut stack = Vec::with_capacity(8);
    let mut locals = [0; 4];
    let mut pc = 0;
    for _ in 0..256 {
        let op = *program.get(pc).ok_or("program ended without halt")?;
        pc += 1;
        match op {
            Op::Push(value) => stack.push(value),
            Op::Load(slot) => stack.push(locals[slot]),
            Op::Store(slot) => locals[slot] = pop(&mut stack)?,
            Op::Add | Op::Sub | Op::Eq | Op::Lt | Op::Or => {
                let right = pop(&mut stack)?;
                let left = pop(&mut stack)?;
                let result = match op {
                    Op::Add => left.wrapping_add(right),
                    Op::Sub => left.wrapping_sub(right),
                    Op::Eq => i32::from(left == right),
                    Op::Lt => i32::from(left < right),
                    _ => i32::from(left != 0 || right != 0),
                };
                stack.push(result);
            }
            Op::Not => {
                let value = pop(&mut stack)?;
                stack.push(i32::from(value == 0));
            }
            Op::JumpIf(target) => {
                if pop(&mut stack)? != 0 {
                    pc = target;
                }
            }
            Op::Requested | Op::Heading | Op::HeadX | Op::HeadY | Op::Size => {
                stack.push(host.read(op));
            }
            Op::Turn => host.turn(pop(&mut stack)?),
            Op::IsFruit => {
                let y = pop(&mut stack)?;
                let x = pop(&mut stack)?;
                stack.push(i32::from(host.fruit_at(x, y)));
            }
            Op::Blocked | Op::Move => {
                let grow = pop(&mut stack)? != 0;
                let y = pop(&mut stack)?;
                let x = pop(&mut stack)?;
                if matches!(op, Op::Move) {
                    host.advance(x, y, grow);
                } else {
                    stack.push(i32::from(host.blocked(x, y, grow)));
                }
            }
            Op::Score => host.score(),
            Op::Spawn => stack.push(i32::from(host.spawn())),
            Op::Lose => host.finish(false),
            Op::Win => host.finish(true),
            Op::Halt => return Ok(()),
        }
    }
    Err("instruction budget exceeded")
}
