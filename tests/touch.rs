//! Played by touch (D108): the game says it plays with the engine's
//! controller (its A152), whose Shift button (its A156) works the tractor's
//! rear and the planter's row, as Shift at the keyboard does.

use engine::prelude::*;
use logger::World;

#[test]
fn the_game_plays_by_the_engines_controller_with_its_shift() {
    assert_eq!(<World as Game>::TOUCH, Touch::Controller);
    const { assert!(<World as Game>::TOUCH_SHIFT) };
    const { assert!(<World as Game>::KEYS, "the controller's Shift is Input::shift, which KEYS lets through") };
}
