//! The line under the footer that says the Studio is not finished. It is there
//! as long as the Studio is on screen: remove it when the Studio is done.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::view::Model;

use super::footer::EDGE;
use crate::arena::left;
use crate::arena::type_scale::BODY;
use crate::{Rect, Ui};

/// The space under the footer of a room `size` big.
fn strip(size: (f32, f32)) -> Rect {
    Rect::new(0.0, size.1 - rem(EDGE), size.0, rem(EDGE))
}

/// Draws the line across the bottom of a room `size` big.
pub fn draw(ui: &mut Ui, m: &Model, size: (f32, f32)) {
    let words = tr(m.lang, Key::StudioUnfinished);
    left(ui, strip(size), rem(2.0), words, BODY, m.theme.ink);
}

#[cfg(test)]
mod tests {
    use luminifex_domain::i18n::Lang;

    use super::*;
    use crate::studio::footer;

    #[test]
    fn the_line_is_read_whole_in_the_smallest_window_in_both_languages() {
        let mut ui = Ui::new();
        ui.begin((960, 664), 1.0);
        for lang in [Lang::En, Lang::Es] {
            let (w, h) = BODY.measure(&mut ui, tr(lang, Key::StudioUnfinished));
            assert!(w <= 960.0 - 2.0 * rem(2.0), "{lang:?}: {w}");
            assert!(h <= rem(EDGE), "{lang:?}: {h}");
        }
    }

    #[test]
    fn it_goes_under_the_buttons_without_touching_them() {
        for size in [(1440.0, 746.0), (960.0, 600.0)] {
            let top = size.1 - rem(EDGE) - footer::height(size.0);
            let strip = strip(size);
            for piece in footer::pieces(size.0, top) {
                assert!(piece.y + piece.h <= strip.y, "{size:?}: {piece:?}");
            }
            assert_eq!(strip.y + strip.h, size.1);
        }
    }
}
