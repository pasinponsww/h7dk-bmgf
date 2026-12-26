//! The home menu the board starts on: a grid of tiles, each opening
//! something, over a dock along the bottom where the dog sits.
//!
//! Two tiles open something: the story (from its "For you" intro) and the
//! photo gallery. The others are empty slots, for whatever comes next.

use geometry::{Point, Rect};

/// What a tile opens.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The story, from its intro.
    Story,
    /// The photo gallery.
    Photos,
    /// Nothing yet.
    Empty,
}

/// Tiles across the screen.
pub const COLS: usize = 3;
/// Rows of tiles.
pub const ROWS: usize = 2;
/// The tiles, left to right and then top to bottom.
pub const TILES: [Tile; COLS * ROWS] = [
    Tile::Story,
    Tile::Photos,
    Tile::Empty,
    Tile::Empty,
    Tile::Empty,
    Tile::Empty,
];

const LEFT: i16 = 18;
const TOP: i16 = 14;
const TILE_W: i16 = 140;
const TILE_H: i16 = 86;
const GAP_X: i16 = 12;
const GAP_Y: i16 = 10;

/// Where tile `i` (an index into [`TILES`]) sits on the screen.
pub const fn tile_rect(i: usize) -> Rect {
    let col = (i % COLS) as i16;
    let row = (i / COLS) as i16;
    Rect::new(
        LEFT + col * (TILE_W + GAP_X),
        TOP + row * (TILE_H + GAP_Y),
        TILE_W,
        TILE_H,
    )
}

/// The tile under `p`, if there is one.
pub fn tile_at(p: Point) -> Option<Tile> {
    (0..TILES.len())
        .find(|&i| tile_rect(i).contains(p))
        .map(|i| TILES[i])
}

/// The index of the first tile that opens `tile`.
pub fn index_of(tile: Tile) -> Option<usize> {
    TILES.iter().position(|t| *t == tile)
}

/// The dock along the bottom of the menu.
pub const DOCK: Rect = Rect::new(10, 208, 460, 58);
const _: () = assert!(
    DOCK.x + DOCK.w <= crate::state::SCREEN_W && DOCK.y + DOCK.h <= crate::state::SCREEN_H,
    "the dock fits on the screen"
);

/// Where the dog sits in the dock: its top-left corner and the size of one
/// sprite pixel.
pub const DOCK_DOG: (i16, i16, u8) = (24, 210, 1);

/// The Home button that goes back to the menu: top left of the intro and of
/// the gallery.
pub const HOME_BUTTON: Rect = Rect::new(8, 6, 72, 26);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::SCREEN_W;

    #[test]
    fn tiles_fit_on_screen_above_the_dock_without_overlapping() {
        for i in 0..TILES.len() {
            let r = tile_rect(i);
            assert!(r.x >= 0 && r.x + r.w <= SCREEN_W, "tile {i}");
            assert!(r.y >= 0 && r.y + r.h < DOCK.y, "tile {i}");
            for j in i + 1..TILES.len() {
                assert!(!r.overlaps(&tile_rect(j), 0), "tiles {i} and {j}");
            }
        }
    }

    #[test]
    fn the_story_and_the_photos_each_have_a_tile() {
        let story = tile_rect(index_of(Tile::Story).unwrap());
        let photos = tile_rect(index_of(Tile::Photos).unwrap());
        let mid = |r: Rect| Point::new(r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(tile_at(mid(story)), Some(Tile::Story));
        assert_eq!(tile_at(mid(photos)), Some(Tile::Photos));
        assert_eq!(tile_at(Point::new(240, 230)), None, "the dock is no tile");
        assert_eq!(tile_at(Point::new(2, 2)), None, "nor is the margin");
    }

    #[test]
    fn the_dock_dog_sits_inside_the_dock() {
        let (x, y, scale) = DOCK_DOG;
        let s = i16::from(scale);
        let (w, h) = (ui::mascot::W as i16 * s, ui::mascot::H as i16 * s);
        assert!(x >= DOCK.x && x + w <= DOCK.x + DOCK.w);
        assert!(y >= DOCK.y && y + h <= DOCK.y + DOCK.h);
    }
}
