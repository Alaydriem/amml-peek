/// The keys that close a container screen in the game: Escape and E, the default inventory key. A rebound inventory
/// key and a close the server starts are not seen.
///
/// Only a new press counts: a key that goes down while the panel tracks a screen ends the panel at the next render
/// of that screen. A key already held when the hover begins, such as the E that opened the inventory, or a key whose
/// release the game did not see, never ends it.
#[derive(Debug, Default)]
pub struct CloseKey {
    // whether a close key was held at the last read
    was_down: bool,
    // a press seen while the panel tracked a screen, not yet applied to that screen
    pressed: bool,
}

impl CloseKey {
    pub const ESCAPE: u16 = 0x1B;
    pub const INVENTORY: u16 = 0x45;

    pub fn new() -> CloseKey {
        CloseKey { was_down: false, pressed: false }
    }

    /// Whether a close key is held. `down` gives whether the user holds a Windows virtual key code.
    pub fn held(down: impl Fn(u16) -> bool) -> bool {
        down(Self::ESCAPE) || down(Self::INVENTORY)
    }

    /// One read of the close keys on a render. `tracking`: the panel tracks a screen. `on_tracked`: the render is of
    /// that screen. True when the panel ends now.
    pub fn step(&mut self, down: bool, tracking: bool, on_tracked: bool) -> bool {
        let press = down && !self.was_down;
        self.was_down = down;
        self.pressed = tracking && (self.pressed || press);
        if self.pressed && on_tracked {
            self.pressed = false;
            return true;
        }
        false
    }
}
