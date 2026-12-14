//! Painted story stills, in the style of the A Link to the Past intro: the prologue before
//! the monolith awakening, a card for each lair boss and the Dark Tower, the ending, and
//! region cards. Every still is optional: when its painting is missing the game keeps the
//! old behaviour (the text crawl, no card, the plain victory text).
use super::*;

/// One prologue or ending still: a painting and the line told under it.
pub(super) struct Slide {
    pub key: &'static str,
    pub text: &'static str,
    /// Text box at the top of the picture (when the subject sits low).
    pub top: bool,
}

pub(super) const PROLOGUE: [Slide; 4] = [
    Slide { key: "prologue1", text: "LONG AGO, THE OLD MONOLITH AND ITS FIVE RUNES KEPT THE REALM IN LIGHT.", top: false },
    Slide { key: "prologue2", text: "THEN THE DARK SORCERER STOLE THE LIGHT AND SEALED IT IN HIS TOWER.", top: false },
    Slide { key: "prologue3", text: "HE GAVE THE RUNES TO FIVE MONSTERS TO GUARD. ONLY THE RUNES CAN OPEN HIS TOWER.", top: false },
    Slide { key: "prologue4", text: "MAGE, THE OLD MONOLITH CALLS YOU. WAKE UP... AND DON'T FORGET TO EAT.", top: true },
];

pub(super) const ENDING: [Slide; 3] = [
    Slide { key: "ending1", text: "THE DARK SORCERER FALLS, AND HIS TOWER CRUMBLES INTO DUST.", top: false },
    Slide { key: "ending2", text: "THE FIVE RUNES SHINE ON THE MONOLITH ONCE MORE, AND LIGHT RETURNS TO THE REALM.", top: false },
    Slide { key: "ending3", text: "AND THE VILLAGE CHEERS FOR ITS NEW ELEMENTAL LEGEND.", top: false },
];

/// Frames a still stays up before moving on by itself (A moves on sooner).
const SLIDE_LEN: i32 = 420;
/// Frames a card stays up (A or START skips it).
const CARD_LEN: i32 = 210;
const FADE: i32 = 18;

/// A full-screen title card that pauses the game while it shows.
pub(super) struct Card {
    pub key: String,
    pub title: String,
    pub sub: String,
    pub t: i32,
}

impl Game {
    // ------------------------------------------------------------ slides
    /// True when every still of the sequence has its painting.
    pub(super) fn has_slides(&self, seq: &[Slide]) -> bool {
        seq.iter().all(|s| self.art.painting(s.key).is_some())
    }

    /// Advance a slide sequence (uses `self.slide` and `self.t`). Returns false once it is over:
    /// after the last still, on START (skip all), or when its paintings are missing.
    pub(super) fn update_slides(&mut self, seq: &[Slide]) -> bool {
        if self.slide >= seq.len() || !self.has_slides(seq) {
            return false;
        }
        self.t += 1;
        if self.p(Btn::Start) {
            self.slide = seq.len();
            self.t = 0;
            return false;
        }
        let typed = Self::typed_chars(self.t) >= seq[self.slide].text.len();
        if self.p(Btn::Fire) && self.t > 4 {
            if typed {
                self.t = SLIDE_LEN; // fade out now
            } else {
                self.t = FADE + seq[self.slide].text.len() as i32 / 2 + 1; // finish the line
            }
        }
        if self.t >= SLIDE_LEN + FADE {
            self.slide += 1;
            self.t = 0;
            self.sfx(Sfx::Select);
            if self.slide >= seq.len() {
                return false;
            }
        }
        true
    }

    fn typed_chars(t: i32) -> usize {
        ((t - FADE).max(0) * 2) as usize
    }

    pub(super) fn draw_slides(&self, scr: &mut Screen, seq: &[Slide]) {
        let Some(s) = seq.get(self.slide) else { return };
        let Some(img) = self.art.painting(s.key) else { return };
        blit_full(scr, img);
        let t = self.t;
        let n = Self::typed_chars(t).min(s.text.len());
        if n > 0 {
            let bottom = if s.top { 22 + 3 * 11 + 10 } else { SH - 6 };
            text_box(scr, s.text, n, bottom);
        }
        // Page dots and the skip hint along the top.
        let (sx0, sy0) = (scr.sx, scr.sy);
        scr.sx = 0;
        scr.sy = 0;
        for i in 0..seq.len() {
            let c = if i == self.slide { WHITE } else { rgb(0x5c5c7c) };
            scr.fill_screen(SW / 2 - seq.len() as i32 * 5 + i as i32 * 10 + 2, 6, 5, 5, c);
        }
        scr.text("START: SKIP", SW - 8 - 11 * 8, 4, rgb(0xa0a0b8), Align::Left, 8);
        scr.sx = sx0;
        scr.sy = sy0;
        fade(scr, t, SLIDE_LEN + FADE);
    }

    // ------------------------------------------------------------ cards
    /// Show a painted card if its painting exists (no card otherwise).
    pub(super) fn show_card(&mut self, key: &str, title: &str, sub: &str) {
        if self.art.painting(key).is_some() {
            self.card = Some(Card { key: key.to_string(), title: title.to_string(), sub: sub.to_string(), t: 0 });
        }
    }

    /// The boss card at the foot of a lair's stairs (lairs 1-5 and the Dark Tower).
    pub(super) fn show_boss_card(&mut self, n: usize) {
        let b = bosses::make_boss(n.clamp(1, 6));
        let sub = if n >= 6 { "THE DARK TOWER".to_string() } else { format!("LAIR {}: {}", n, dungeon::dungeon_name(n)) };
        self.show_card(&format!("boss{}", n.clamp(1, 6)), b.name, &sub);
    }

    pub(super) fn update_card(&mut self) {
        let Some(c) = self.card.as_mut() else { return };
        c.t += 1;
        let t = c.t;
        if t > 20 && t < CARD_LEN && (self.p(Btn::Start) || self.p(Btn::Fire)) {
            if let Some(c) = self.card.as_mut() {
                c.t = CARD_LEN;
            }
        }
        if t >= CARD_LEN + FADE {
            self.card = None;
        }
    }

    pub(super) fn draw_card(&self, scr: &mut Screen) {
        let Some(c) = &self.card else { return };
        let Some(img) = self.art.painting(&c.key) else { return };
        scr.ui();
        scr.unclip();
        blit_full(scr, img);
        let (sx0, sy0) = (scr.sx, scr.sy);
        scr.sx = 0;
        scr.sy = 0;
        // Name plate low on the picture, sliding in after the fade.
        let slide = ((c.t - FADE) as f32 / 16.0).clamp(0.0, 1.0);
        let y = SH - 52;
        let a = 0.78 * slide;
        if a > 0.0 {
            scr.blend_screen(0, y, SW, 42, rgb(0x080418), a);
            scr.blend_screen(0, y, SW, 1, rgb(0xd8d0f8), a);
            scr.blend_screen(0, y + 41, SW, 1, rgb(0xd8d0f8), a);
        }
        if slide >= 1.0 {
            scr.text(&c.title, SW / 2, y + 6, rgb(0xfcbc3c), Align::Center, 16);
            scr.text(&c.sub, SW / 2, y + 28, rgb(0xd8d0f8), Align::Center, 8);
        }
        scr.sx = sx0;
        scr.sy = sy0;
        fade(scr, c.t, CARD_LEN + FADE);
    }
}

/// Draw a 320x240 painting over the whole screen.
fn blit_full(scr: &mut Screen, img: &Sprite) {
    let (sx0, sy0) = (scr.sx, scr.sy);
    scr.sx = 0;
    scr.sy = 0;
    scr.fill_screen(0, 0, SW, SH, BLACK);
    scr.blit_hd(img, ((SW - img.w) / 2) as f32, ((SH - img.h) / 2) as f32, false);
    scr.sx = sx0;
    scr.sy = sy0;
}

/// Fade in over the first frames and out over the last ones (t runs 0..end).
fn fade(scr: &mut Screen, t: i32, end: i32) {
    let a = if t < FADE {
        1.0 - t as f32 / FADE as f32
    } else if t > end - FADE {
        (t - (end - FADE)) as f32 / FADE as f32
    } else {
        0.0
    };
    if a > 0.0 {
        scr.blend_screen(0, 0, SW, SH, BLACK, a.min(1.0));
    }
}

/// SNES dialogue box with word wrap, its bottom edge at `bottom` (screen pixels). The text
/// is wrapped whole, then only its first `shown` characters are drawn (typewriter).
fn text_box(scr: &mut Screen, s: &str, shown: usize, bottom: i32) {
    let mut lines: Vec<String> = vec![];
    let mut line = String::new();
    for w in s.split(' ') {
        if line.len() + w.len() + 1 > 36 && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    let (sx0, sy0) = (scr.sx, scr.sy);
    scr.sx = 0;
    scr.sy = 0;
    // Always room for three lines, so the box doesn't jump while the text types in.
    let h = 3 * 11 + 10;
    let y = bottom - h;
    scr.blend_screen(8, y, SW - 16, h, rgb(0x080418), 0.86);
    scr.frame_rect(8, y, SW - 16, h, rgb(0xd8d0f8));
    scr.frame_rect(10, y + 2, SW - 20, h - 4, rgb(0x5c4880));
    let mut left = shown;
    for (i, l) in lines.iter().enumerate().take(3) {
        let n = left.min(l.len());
        scr.text(&l[..n], 18, y + 6 + i as i32 * 11, WHITE, Align::Left, 8);
        left = left.saturating_sub(l.len() + 1);
    }
    scr.sx = sx0;
    scr.sy = sy0;
}
