use retro_snake::{Game, Phase, SIZE};

#[test]
fn opposite_direction_is_ignored_and_wall_ends_game() {
    let mut game = Game::new(15);
    game.tick(3);
    assert_eq!(game.tile(8, 8), 2);
    for _ in 0..8 {
        game.tick(-1);
    }
    assert_eq!(game.phase(), Phase::Lost);
    assert_eq!(game.tile(15, 8), 2);
}

fn snapshot(game: &Game) -> Vec<i32> {
    (0..SIZE)
        .flat_map(|y| (0..SIZE).map(move |x| game.tile(x, y)))
        .collect()
}

#[test]
fn generated_input_preserves_board_properties() {
    for seed in 1..=128_u32 {
        let mut a = Game::new(seed);
        let mut b = Game::new(seed);
        let mut rng = seed;
        for _ in 0..80 {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let direction = ((rng >> 24) % 6) as i32 - 1;
            let before = snapshot(&a);
            let phase = a.phase();
            let score = a.score();
            a.tick(direction);
            b.tick(direction);
            let board = snapshot(&a);
            assert_eq!(board, snapshot(&b), "seed {seed}");
            assert_eq!(a.score(), b.score());
            assert_eq!(a.phase(), b.phase());
            assert_eq!(board.iter().filter(|&&tile| tile == 2).count(), 1);
            assert_eq!(
                board.iter().filter(|&&tile| tile == 1 || tile == 2).count(),
                (a.score() + 3) as usize
            );
            assert_eq!(
                board.iter().filter(|&&tile| tile == 3).count(),
                usize::from(a.phase() != Phase::Won)
            );
            assert!((score..=score + 1).contains(&a.score()));
            if phase != Phase::Playing {
                assert_eq!(board, before);
            }
        }
    }
}
