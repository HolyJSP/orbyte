//! Keeps Steam's overlay off the stream. Steam draws it into the game's own picture, so it can't be cut out
//! afterward. Instead the game's picture stands still from the moment you open it until it's closed.
//!
//! Steam doesn't say when its overlay is open, so this goes by what can be seen from outside: Shift+Tab, Esc, and
//! the mouse pointer, which a game hides while you play. When it can't be sure, the picture stays still: a stream
//! that stands still a moment too long is better than one that shows your messages.

/// The overlay fades out, so wait this long after it closes.
const FADE: u64 = 400;

/// What's going on right now.
#[derive(Clone, Copy, Default)]
pub struct Look {
    /// The game is the window you're using.
    pub front: bool,
    /// Shift and Tab are both down.
    pub keys: bool,
    pub esc: bool,
    /// The mouse pointer can be seen.
    pub pointer: bool,
    /// The hotkey or button was pressed.
    pub flip: bool,
    /// The game was closed.
    pub gone: bool,
}

#[derive(Default)]
pub struct Veil {
    on: bool,
    /// Turned on with the hotkey, so only that turns it off.
    by_hand: bool,
    was: Look,
    /// The pointer was hidden when it opened and came up since. Then it says when the overlay is gone.
    tells: bool,
    hidden_when: bool,
    /// Since when the pointer is hidden again.
    away: Option<u64>,
    /// When to show the game again.
    until: Option<u64>,
}

impl Veil {
    /// Call for every picture. Says whether the game has to stand still.
    pub fn look(&mut self, l: Look, ms: u64) -> bool {
        let was = std::mem::replace(&mut self.was, l);
        let pressed = l.front && l.keys && !was.keys;
        if l.gone {
            self.on = false;
        } else if l.flip {
            self.on = !self.on;
            (self.by_hand, self.until) = (self.on, None);
        } else if !self.on {
            if pressed {
                // Go by the pointer from just before: Steam may already have brought it up.
                *self = Veil { on: true, hidden_when: !was.pointer, was: l, ..Default::default() };
            }
        } else if !self.by_hand {
            if pressed {
                // Closing it, or opening it again while it was still fading out.
                self.until = if self.until.is_some() { None } else { Some(ms + FADE) };
                self.away = None;
            }
            if l.front {
                self.tells |= self.hidden_when && l.pointer;
                if self.tells && !l.pointer {
                    let since = *self.away.get_or_insert(ms);
                    if ms >= since + FADE {
                        self.on = false;
                    }
                } else {
                    self.away = None;
                }
                if !self.tells && l.esc && !was.esc && self.until.is_none() {
                    self.until = Some(ms + FADE);
                }
            }
            if self.until.is_some_and(|t| ms >= t) {
                self.on = false;
            }
        }
        self.on
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Game(Veil, u64, Look);
    impl Game {
        fn new(pointer: bool) -> Game {
            let mut g = Game(Veil::default(), 0, Look { front: true, pointer, ..Default::default() });
            assert!(!g.go(100));
            g
        }
        /// This much later, looking 60 times a second. Says how it ends.
        fn go(&mut self, ms: u64) -> bool {
            let end = self.1 + ms;
            let mut on = self.0.look(self.2, self.1);
            while self.1 < end {
                self.1 += 16;
                on = self.0.look(self.2, self.1);
            }
            on
        }
        fn tab(&mut self) -> bool {
            self.2.keys = true;
            let at_once = self.0.look(self.2, self.1);
            self.go(80);
            self.2.keys = false;
            at_once
        }
        fn esc(&mut self) {
            self.2.esc = true;
            self.go(80);
            self.2.esc = false;
        }
    }

    #[test]
    fn hides_at_once_and_comes_back_after_the_fade() {
        for pointer in [false, true] {
            let mut g = Game::new(pointer);
            assert!(g.tab(), "the very first picture is already the old one");
            g.2.pointer = true;
            assert!(g.go(60_000), "and it stays, however long");
            g.tab();
            assert!(g.go(200), "still fading out");
            g.2.pointer = pointer;
            assert!(!g.go(500));
        }
    }
    #[test]
    fn closed_with_the_mouse_or_esc_while_playing() {
        let mut g = Game::new(false);
        g.tab();
        g.2.pointer = true;
        g.go(3000);
        g.esc(); // may only have closed a chat inside it, and the pointer still says it's open
        assert!(g.go(2000));
        g.2.pointer = false;
        assert!(g.go(200));
        assert!(!g.go(400));
    }
    #[test]
    fn the_pointer_only_counts_when_it_can_be_trusted() {
        // Opened from the game's menu, where there's a pointer anyway. Steam hiding it for its own means nothing.
        let mut g = Game::new(true);
        g.tab();
        g.2.pointer = false;
        assert!(g.go(10_000));
        g.esc();
        assert!(!g.go(500));
        // A blink of the pointer isn't the overlay closing.
        let mut g = Game::new(false);
        g.tab();
        g.2.pointer = true;
        g.go(1000);
        g.2.pointer = false;
        g.go(200);
        g.2.pointer = true;
        assert!(g.go(5000));
        // In another window the pointer is somebody else's.
        (g.2.front, g.2.pointer) = (false, false);
        assert!(g.go(5000));
    }
    #[test]
    fn opened_again_while_fading() {
        let mut g = Game::new(true);
        g.tab();
        g.go(1000);
        g.tab();
        g.go(100);
        g.tab();
        assert!(g.go(5000));
    }
    #[test]
    fn only_in_the_game_and_by_hand() {
        // Shift+Tab somewhere else goes back a field.
        let mut g = Game::new(true);
        g.2.front = false;
        assert!(!g.tab());
        // Keys held while coming back to the game don't count either.
        let mut g = Game::new(false);
        (g.2.front, g.2.keys) = (false, true);
        g.go(100);
        g.2.front = true;
        assert!(!g.go(100));
        g.2.keys = false;
        // By hand it stays until it's pressed again, whatever else happens.
        g.2.flip = true;
        assert!(g.0.look(g.2, g.1));
        g.2.flip = false;
        g.tab();
        g.esc();
        assert!(g.go(9000));
        g.2.flip = true;
        assert!(!g.0.look(g.2, g.1));
        g.2.flip = false;
        // The hotkey also ends one that Shift+Tab started, and a game that closes always does.
        g.tab();
        g.2.flip = true;
        assert!(!g.0.look(g.2, g.1));
        g.2.flip = false;
        g.tab();
        g.2.gone = true;
        assert!(!g.go(50));
    }
}
