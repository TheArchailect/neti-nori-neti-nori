//! The guarantees in `README.md`, checked on the built-in puzzles from the rules alone.

use neti_nori_puzzle_rules::{
    Board, Domino, Puzzle, cell_neighbours, dominoes_of_tiles, puzzle_count_of_size,
    puzzle_of_size, puzzle_set_sizes, tiles_of_dominoes,
};

fn built_in_puzzle(size: usize, index: usize) -> Puzzle {
    puzzle_of_size(size, index).expect("the size has a built-in set")
}

/// Every set of dominoes that share no cell and do not sit side by side.
fn all_domino_sets(size: usize) -> Vec<Vec<Domino>> {
    let dominoes: Vec<Domino> = (0..size * size)
        .flat_map(|cell| {
            cell_neighbours(size, cell)
                .filter(move |neighbour| *neighbour > cell)
                .map(move |neighbour| [cell, neighbour])
        })
        .collect();
    let fits_beside = |set: &Vec<Domino>, domino: Domino| {
        !set.iter().flatten().any(|cell| {
            domino.contains(cell)
                || domino
                    .iter()
                    .any(|own| cell_neighbours(size, *own).any(|neighbour| neighbour == *cell))
        })
    };
    let mut sets = vec![Vec::new()];
    let mut to_extend: Vec<(usize, Vec<Domino>)> = vec![(0, Vec::new())];
    while let Some((from, set)) = to_extend.pop() {
        for (index, domino) in dominoes.iter().enumerate().skip(from) {
            if fits_beside(&set, *domino) {
                let mut extended = set.clone();
                extended.push(*domino);
                sets.push(extended.clone());
                to_extend.push((index + 1, extended));
            }
        }
    }
    sets
}

fn every_tile_arrangement_of_a_four_by_four_board() -> impl Iterator<Item = Vec<bool>> {
    (0u32..1 << 16).map(|bits| (0..16).map(|cell| bits >> cell & 1 == 1).collect())
}

fn regions_are_connected(board: &Board) -> bool {
    (0..board.region_count()).all(|region| {
        let cells: Vec<usize> = (0..board.region_of_cell.len())
            .filter(|cell| board.region_of_cell[*cell] as usize == region)
            .collect();
        let Some(first) = cells.first() else {
            return false;
        };
        let mut reached = vec![*first];
        let mut next = 0;
        while next < reached.len() {
            for neighbour in cell_neighbours(board.size, reached[next]) {
                if board.region_of_cell[neighbour] as usize == region
                    && !reached.contains(&neighbour)
                {
                    reached.push(neighbour);
                }
            }
            next += 1;
        }
        reached.len() == cells.len()
    })
}

#[test]
fn every_size_from_four_to_fourteen_has_a_built_in_set() {
    assert_eq!(puzzle_set_sizes(), (4..=14).collect::<Vec<usize>>());
    assert!(
        puzzle_set_sizes()
            .into_iter()
            .all(|size| puzzle_count_of_size(size) > 0)
    );
}

#[test]
fn exactly_one_tile_arrangement_wins_on_a_four_by_four_board() {
    for index in 0..8 {
        let puzzle = built_in_puzzle(4, index);
        let winners: Vec<Vec<bool>> = every_tile_arrangement_of_a_four_by_four_board()
            .filter(|tiles| {
                puzzle
                    .board_for_domino_set(&dominoes_of_tiles(4, tiles))
                    .is_solved_by(tiles)
            })
            .collect();
        assert_eq!(winners, vec![puzzle.answer_tiles()], "puzzle {index}");
    }
}

#[test]
fn the_final_board_alone_has_exactly_one_solution() {
    for size in [4, 5, 6] {
        let sets = all_domino_sets(size);
        for index in 0..2 {
            let puzzle = built_in_puzzle(size, index);
            let solving: Vec<Vec<bool>> = sets
                .iter()
                .map(|dominoes| tiles_of_dominoes(size, dominoes))
                .filter(|tiles| puzzle.final_board.is_solved_by(tiles))
                .collect();
            assert_eq!(
                solving,
                vec![puzzle.answer_tiles()],
                "{size}×{size}, puzzle {index}"
            );
            assert_eq!(
                puzzle.board_for_domino_set(&puzzle.answer),
                puzzle.final_board
            );
            assert!(regions_are_connected(&puzzle.final_board));
        }
    }
}

#[test]
fn every_board_is_true_to_the_answer_and_connected() {
    for size in [4, 5] {
        let puzzle = built_in_puzzle(size, 9);
        let answer_tiles = puzzle.answer_tiles();
        for dominoes in &all_domino_sets(size) {
            let board = puzzle.board_for_domino_set(dominoes);
            assert_eq!(board.region_count(), puzzle.answer.len(), "{dominoes:?}");
            assert!(board.is_solved_by(&answer_tiles), "{dominoes:?}");
            assert!(regions_are_connected(&board), "{dominoes:?}");
        }
    }
}

#[test]
fn the_first_board_shows_a_domino_without_giving_the_answer_away() {
    for (size, puzzles) in [(4, 100), (5, 40), (6, 6)] {
        let sets = all_domino_sets(size);
        for index in 0..puzzles {
            let puzzle = built_in_puzzle(size, index);
            let domino_count = puzzle.answer.len();
            let board = puzzle.board_for_domino_set(&[]);
            assert_eq!(board, puzzle.first_board);
            assert_eq!(
                board.region_count(),
                domino_count,
                "{size}×{size}, puzzle {index}"
            );
            assert!(
                board.is_solved_by(&puzzle.answer_tiles()),
                "{size}×{size}, puzzle {index}"
            );
            assert!(
                regions_are_connected(&board),
                "{size}×{size}, puzzle {index}"
            );
            let two_cell_regions_on_answer_dominoes = (0..domino_count as u16).filter(|region| {
                let mut cells =
                    (0..size * size).filter(|cell| board.region_of_cell[*cell] == *region);
                let first_two = [cells.next().unwrap_or(0), cells.next().unwrap_or(0)];
                cells.next().is_none() && puzzle.answer.contains(&first_two)
            });
            assert!(
                two_cell_regions_on_answer_dominoes.count() >= (domino_count / 4).max(1),
                "{size}×{size}, puzzle {index}"
            );
            let full_sets = sets
                .iter()
                .filter(|dominoes| dominoes.len() == domino_count);
            let solutions =
                full_sets.filter(|dominoes| board.is_solved_by(&tiles_of_dominoes(size, dominoes)));
            assert!(solutions.count() >= 2, "{size}×{size}, puzzle {index}");
        }
    }
}

#[test]
fn the_clues_of_every_board_together_leave_only_the_answer() {
    let sets = all_domino_sets(4);
    for index in 0..4 {
        let puzzle = built_in_puzzle(4, index);
        let boards: Vec<Board> = sets
            .iter()
            .map(|dominoes| puzzle.board_for_domino_set(dominoes))
            .collect();
        let full_sets = sets
            .iter()
            .filter(|dominoes| dominoes.len() == puzzle.answer.len());
        let solutions_left: Vec<Vec<bool>> = full_sets
            .map(|dominoes| tiles_of_dominoes(4, dominoes))
            .filter(|tiles| boards.iter().all(|board| board.is_solved_by(tiles)))
            .collect();
        assert_eq!(
            solutions_left,
            vec![puzzle.answer_tiles()],
            "puzzle {index}"
        );
    }
}
