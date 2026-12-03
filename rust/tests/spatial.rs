use polyfrost_design::spatial::{Direction, Rect, enter, next, ranked, score};

fn grid() -> Vec<(usize, Rect)> {
    (0..9)
        .map(|i| {
            let col = (i % 3) as f32;
            let row = (i / 3) as f32;
            (i, Rect::new(col * 110.0, row * 50.0, 100.0, 40.0))
        })
        .collect()
}

#[test]
fn moves_to_the_neighbour_in_a_grid() {
    let cells = grid();
    let from = cells[4].1;
    let others: Vec<_> = cells.iter().copied().filter(|(i, _)| *i != 4).collect();
    assert_eq!(next(from, &others, Direction::Right), Some(5));
    assert_eq!(next(from, &others, Direction::Left), Some(3));
    assert_eq!(next(from, &others, Direction::Up), Some(1));
    assert_eq!(next(from, &others, Direction::Down), Some(7));
    assert_eq!(ranked(from, &others, Direction::Right), vec![5, 2, 8]);
}

#[test]
fn ignores_targets_behind_or_empty() {
    let from = Rect::new(100.0, 100.0, 50.0, 20.0);
    let behind = Rect::new(0.0, 100.0, 50.0, 20.0);
    let empty = Rect::new(200.0, 100.0, 0.0, 20.0);
    assert_eq!(score(from, behind, Direction::Right), None);
    assert_eq!(
        next(from, &[(0, behind), (1, empty)], Direction::Right),
        None
    );
}

#[test]
fn prefers_targets_in_the_beam() {
    let from = Rect::new(0.0, 0.0, 100.0, 40.0);
    let in_beam = Rect::new(0.0, 200.0, 100.0, 40.0);
    let near_but_off = Rect::new(150.0, 60.0, 100.0, 40.0);
    assert_eq!(
        next(from, &[(0, near_but_off), (1, in_beam)], Direction::Down),
        Some(1)
    );
}

#[test]
fn ties_keep_the_first_candidate() {
    let from = Rect::new(0.0, 0.0, 10.0, 10.0);
    let a = Rect::new(20.0, 0.0, 10.0, 10.0);
    assert_eq!(next(from, &[(7, a), (8, a)], Direction::Right), Some(7));
}

#[test]
fn enter_picks_the_nearest_edge() {
    let from = Rect::new(0.0, 0.0, 300.0, 300.0);
    let inside = [
        (0, Rect::new(10.0, 200.0, 50.0, 20.0)),
        (1, Rect::new(200.0, 10.0, 50.0, 20.0)),
        (2, Rect::new(125.0, 10.0, 50.0, 20.0)),
    ];
    assert_eq!(enter(from, &inside, Direction::Down), Some(2));
    assert_eq!(enter(from, &inside, Direction::Right), Some(0));
}
