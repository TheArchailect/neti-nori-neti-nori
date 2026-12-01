# Neti-Nori Neti-Nori puzzle rules

The puzzle rules of Neti-Nori Neti-Nori, with no engine code.

## The rule

Norinori: every region holds exactly two tiles, and every tile has exactly one neighbouring tile,
so the tiles form dominoes that never touch.

## Boards that change

The answer never changes, but the board is redrawn whenever a domino is made or broken. Every
board is true to the answer: each of its regions holds exactly two of the answer's tiles. So each
board is a clue, and the puzzle is to combine the clues of many boards. A board depends only on
the puzzle's seed and the dominoes on it, so the same tiles always bring back the same board. The
first board has two-cell regions, each showing one domino of the answer, as a place to start.

## Why each puzzle has exactly one answer

- No board other than the final one is solved by the dominoes that brought it up, so dominoes can
  only win on the final board.
- The final board is an ordinary Norinori board whose only solution is the answer: a puzzle is kept
  only when a complete search of that board finds nothing else.
- A puzzle is also kept only when the first board and the boards of single dominoes together force
  every cell by the rules alone, so the answer can be reasoned out without guessing.

Any position can reach the answer by lifting the wrong tiles and placing the missing ones.

## Puzzle sets

Generating a large puzzle can take minutes, so puzzles are generated beforehand:
`puzzle_sets/size_N.puzzles` holds the puzzles of N×N boards, and the game plays the sizes found
there. To generate more sizes:

    cargo run --release -p neti_nori_puzzle_rules --features puzzle_set_generation --bin generate_puzzle_sets -- 15 16
