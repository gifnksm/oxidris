<!-- rumdl-disable MD063 -->
<!-- cargo-sync-rdme title [[ -->
# oxidris-engine
<!-- cargo-sync-rdme ]] -->
<!-- rumdl-enable MD063 -->

<!-- cargo-sync-rdme rustdoc [[ -->
Tetris game engine for AI training, evaluation, and human play.

This crate provides a Tetris-like game engine that supports both human players
and AI agents. It implements core Tetris mechanics with some simplifications
that make it suitable for training, statistical analysis, and gameplay.

## Architecture

The crate is organized into two main modules:

* [`core`] - Core data structures (pieces, board representations)
* [`engine`] - Game logic (field state, session management, piece generation)

## Important Design Decisions

The engine uses simplified gameplay rules and supports deterministic sessions
for AI evaluation.

### Simplified Rotation System

This engine uses a **simplified rotation system**, not full Super Rotation
System (SRS):

* Basic rotation with simple 4-direction wall kicks (up, down, left, right)
* No official SRS kick tables or piece-specific patterns
* No T-spin detection or spin scoring

**Rationale**: The simplified system is consistent and deterministic, reducing
the search space for AI placement evaluation while still allowing most
reasonable placements. This makes it well-suited for training and analysis,
though strategies learned here may not transfer directly to standard Tetris.

### Standard Features

The following are implemented according to modern Tetris guidelines:

* ✅ 7-bag piece generation (even distribution, no long droughts)
* ✅ Standard hold system
* ✅ 10×20 board dimensions
* ✅ Standard piece shapes and rotations

## Usage

The engine supports both programmatic control (for AI agents) and human play.
Typical usage involves creating a [`GameField`] or [`GameSession`] and executing
moves:

````rust
use oxidris_engine::GameField;

let mut field = GameField::new();

// Manipulate the falling piece
if let Some(piece) = field.falling_piece().left() {
    field.set_falling_piece(piece).ok();
}

if let Some(piece) = field
    .falling_piece()
    .rotated_right()
    .super_rotated_right(field.board())
{
    field.set_falling_piece(piece).ok();
}

// Complete the placement
let (lines_cleared, result) = field.complete_piece_drop();
````

For high-level gameplay with automatic gravity and statistics, use [`GameSession`]:

````rust
use oxidris_engine::GameSession;

let mut session = GameSession::new(60.0); // 60 FPS

// Move and rotate
session.try_move_left().ok();
session.try_rotate_right().ok();

// Hard drop
session.hard_drop_and_complete();
````

## Implementation Details

For detailed information about mechanics, simplifications, and implications for
both AI development and gameplay, see `docs/architecture/engine/README.md` in
the repository.

Key topics covered there:

* Rotation system details and limitations
* What features are simplified vs. standard
* Performance optimizations (bit-board representation)
* Implications for AI training, evaluation, and human play

[`core`]: https://docs.rs/oxidris-engine/0.1.0/oxidris_engine/core/index.html "mod oxidris_engine::core"
[`engine`]: https://docs.rs/oxidris-engine/0.1.0/oxidris_engine/engine/index.html "mod oxidris_engine::engine"
[`GameField`]: https://docs.rs/oxidris-engine/0.1.0/oxidris_engine/engine/game_field/struct.GameField.html "struct oxidris_engine::engine::game_field::GameField"
[`GameSession`]: https://docs.rs/oxidris-engine/0.1.0/oxidris_engine/engine/game_session/struct.GameSession.html "struct oxidris_engine::engine::game_session::GameSession"
<!-- cargo-sync-rdme ]] -->
