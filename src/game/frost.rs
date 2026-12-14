//! The Frostmarch: a frozen region east of Mirefen (world.rs `add_frostmarch`), its
//! monsters, the Frost Wyrm mini-boss and the Rimewater Cavern side dungeon.
//!
//! * SNOW WOLF - circles at a distance, crouches, then lunges in a straight line.
//! * YETI - lumbers after you and hurls big snowballs.
//! * FROST WRAITH - floats out of reach and casts a fan of ice shards.
//! * ICE BEETLE - curls up under its crystal shell after a hit; only fire or earth crack
//!   the shell, so swap elements or wait for it to peek out.
//! * FROST WYRM (mini-boss) - breathes frost, then burrows and tunnels under the snow to
//!   burst out beneath you. A fire bolt down its throat while it rears to breathe scorches
//!   it and leaves it dazed. Reward: a heart container.
//! * RIMEWATER CAVERN (side dungeon, format 2 level `levels/side_15.json`) - optional,
//!   outside the five lairs and the Dark Tower. Its great chest holds the Frost Ward
//!   charm: Ice attacks do half damage to you.
use super::*;

/// Dungeon number of the Rimewater Cavern (after the lairs 1-6 and the caves 7-14).
pub(super) const FROST_N: usize = crate::keepdef::SIDE_DUNGEON;
/// Charm from the Rimewater Cavern's great chest (SaveData::charms bit).
pub(super) const CHARM_FROST: u8 = 8;

const FROST_POOL: &[EK] = &[EK::Wolf, EK::Wolf, EK::Yeti, EK::Wraith, EK::Beetle, EK::Beetle];

pub(super) fn is_frost_kind(k: EK) -> bool {
    matches!(k, EK::Wolf | EK::Yeti | EK::Wraith | EK::Beetle | EK::Wyrm)
}
/// (hp, speed, w, h, touch, element) like `encounters::enc_stats`.
pub(super) fn frost_stats(k: EK) -> Option<(f32, f32, f32, f32, i32, Elem)> {
    Some(match k {
        EK::Wolf => (5.0, 0.9, 12.0, 9.0, 2, Elem::Ice),
        EK::Yeti => (14.0, 0.4, 16.0, 18.0, 4, Elem::Ice),
        EK::Wraith => (6.0, 0.55, 10.0, 12.0, 2, Elem::Ice),
        EK::Beetle => (6.0, 0.45, 12.0, 9.0, 2, Elem::Ice),
        EK::Wyrm => (120.0, 0.5, 30.0, 20.0, 3, Elem::Ice),
        _ => return None,
    })
}
/// Monster strength tier for a theme: the Frostmarch fights like Mirefen.
pub(super) fn tier(theme: usize) -> usize {
    if theme == THEME_FROST || theme == THEME_RIME {
        2
    } else {
        theme.min(3)
    }
}
/// Which monsters roam areas of a theme.
pub(super) fn pool(theme: usize) -> &'static [EK] {
    if theme == THEME_FROST || theme == THEME_RIME {
        FROST_POOL
    } else {
        POOLS[theme.min(3)]
    }
}

// Wyrm modes.
const W_ROAM: u8 = 0;
const W_REAR: u8 = 1;
const W_BREATH: u8 = 2;
const W_DIVE: u8 = 3;
const W_UNDER: u8 = 4;
const W_DAZED: u8 = 5;
const W_RISE: u8 = 6;
const DIVE_T: i32 = 24;

impl Game {
    /// Frost Ward: Ice attacks hurt half as much.
    pub(super) fn frost_ward(&self, dmg: i32, el: Elem) -> i32 {
        if el == Elem::Ice && self.s.charms & CHARM_FROST != 0 {
            (dmg + 1) / 2
        } else {
            dmg
        }
    }

    // ------------------------------------------------------------ room entry
    pub(super) fn enter_wyrm_room(&mut self) {
        if self.done(MINI_WYRM) {
            return;
        }
        let (c, r) = self.rooms[self.room].center_tile();
        let (cx, cy) = tile_center(c, r);
        let mut w = self.make_mini(EK::Wyrm, MINI_WYRM, cx, cy - 30.0);
        w.mode = W_UNDER;
        w.timer = 40;
        w.touch = 0;
        self.enemies.push(w);
        self.show_msg("THE SNOW HEAVES... A FROST WYRM COILS BENEATH THE DRIFTS!");
        self.sfx(Sfx::Roar);
    }

    // ------------------------------------------------------------ hits
    /// Frostmarch reactions to a hit; None when the kind isn't one of ours.
    pub(super) fn frost_hit(&mut self, e: &mut Enemy, el: Elem) -> Option<bool> {
        Some(match e.k {
            EK::Beetle => {
                let cracks = matches!(el, Elem::Fire | Elem::Earth);
                if e.mode == 1 {
                    if cracks {
                        e.mode = 0;
                        e.timer = 0;
                        self.float("CRACKED!", e.x - 28.0, e.y - 18.0, rgb(0xfc9838));
                        self.spark(e.x, e.y, rgb(0xa4e4fc));
                        true
                    } else {
                        if e.tip <= 0 {
                            e.tip = 30;
                            self.float("CLINK!", e.x - 20.0, e.y - 18.0, rgb(0xa4e4fc));
                        }
                        e.flash = 2;
                        self.sfx(Sfx::Click);
                        false
                    }
                } else {
                    if !cracks {
                        // It takes this hit, then hides under its shell.
                        e.mode = 1;
                        e.timer = 150;
                    }
                    true
                }
            }
            EK::Wyrm => match e.mode {
                W_UNDER => false,
                W_REAR | W_BREATH if el == Elem::Fire => {
                    e.mode = W_DAZED;
                    e.timer = 150;
                    e.touch = 0;
                    self.float("SCORCHED!", e.x - 36.0, e.y - 34.0, rgb(0xfc9838));
                    self.embers(e.x, e.y - 10.0, 12, 1.2);
                    self.sfx(Sfx::Ignite);
                    true
                }
                _ => true,
            },
            k if is_frost_kind(k) => true,
            _ => return None,
        })
    }

    pub(super) fn wyrm_defeated(&mut self, e: &Enemy) {
        let (x, y) = (e.x, e.y);
        for i in 0..10 {
            let a = i as f32 * 2.399;
            self.add_item(IK::Coin, x + a.cos() * 14.0, y + a.sin() * 9.0, 15, Elem::Neutral);
        }
        self.s.max_hp += 4;
        self.s.hp = self.s.max_hp;
        self.show_msg("THE FROST WYRM SHATTERS INTO A STORM OF ICE. A HEART CONTAINER! MAX LIFE UP.");
        if let Some(m) = self.msg.as_mut() {
            m.1 = 260;
        }
        self.sfx(Sfx::Fanfare);
        self.shatter(x, y, 40.0, 30.0);
        self.finish_mini(MINI_WYRM);
    }

    // ------------------------------------------------------------ behaviours
    pub(super) fn upd_frost(&mut self, e: &mut Enemy, f: f32) {
        let (px, py) = (self.pl.x, self.pl.y);
        let d = dist(e.x, e.y, px, py);
        let a = ang(e.x, e.y, px, py);
        match e.k {
            EK::Wolf => match e.mode {
                // Crouch before the lunge (a clear tell).
                1 => {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.mode = 2;
                        e.timer = 22;
                        e.vx = a.cos() * e.spd * 3.2;
                        e.vy = a.sin() * e.spd * 3.2;
                    }
                }
                2 => {
                    e.timer -= 1;
                    let (hx, hy) = self.move_box(&mut e.x, &mut e.y, e.w, e.h, e.vx * f, e.vy * f);
                    if e.timer <= 0 || hx || hy {
                        e.mode = 0;
                        e.timer = self.rng.irange(70, 130);
                        e.vx *= 0.3;
                        e.vy *= 0.3;
                    }
                }
                _ => {
                    e.timer -= 1;
                    if d > 120.0 {
                        self.wander_frost(e);
                    } else {
                        // Circle the mage at a distance.
                        let side = if e.id % 2 == 0 { PI / 2.0 } else { -PI / 2.0 };
                        let pull: f32 = if d > 70.0 { 0.5 } else if d < 50.0 { -0.5 } else { 0.0 };
                        let b = a + side * (1.0 - pull.abs());
                        e.vx = b.cos() * e.spd + a.cos() * pull * e.spd;
                        e.vy = b.sin() * e.spd + a.sin() * pull * e.spd;
                        if e.timer <= 0 && d < 95.0 {
                            e.mode = 1;
                            e.timer = 20;
                            e.vx = 0.0;
                            e.vy = 0.0;
                            return;
                        }
                    }
                    let (hx, hy) = self.move_box(&mut e.x, &mut e.y, e.w, e.h, e.vx * f, e.vy * f);
                    if hx || hy {
                        e.turn = 0;
                    }
                }
            },
            EK::Yeti => {
                if e.mode == 1 {
                    e.timer -= 1;
                    if e.timer == 8 {
                        let (hx, hy) = (e.x, e.y - e.h / 2.0 - 4.0);
                        let a2 = ang(hx, hy, px, py);
                        self.eshot_x(hx, hy, a2, 1.5, Elem::Ice, Shot::Orb, 3.5, 3.0, 400);
                    }
                    if e.timer <= 0 {
                        e.mode = 0;
                    }
                    return;
                }
                if d < 150.0 {
                    e.vx = a.cos() * e.spd;
                    e.vy = a.sin() * e.spd;
                } else {
                    self.wander_frost(e);
                }
                let (hx, hy) = self.move_box(&mut e.x, &mut e.y, e.w, e.h, e.vx * f, e.vy * f);
                if hx || hy {
                    e.turn = 0;
                }
                let r = if f < 1.0 { e.rate * 2 } else { e.rate };
                if e.t % r == 0 && d < 140.0 && d > 30.0 {
                    e.mode = 1;
                    e.timer = 30;
                }
            }
            EK::Wraith => {
                // Keep a little way off, drifting sideways.
                let want = if d < 60.0 { -1.0 } else if d > 90.0 { 1.0 } else { 0.0 };
                let b = a + PI / 2.0;
                e.vx += (a.cos() * want + b.cos() * 0.4) * 0.03;
                e.vy += (a.sin() * want + b.sin() * 0.4) * 0.03;
                let s = e.vx.hypot(e.vy);
                if s > e.spd {
                    e.vx *= e.spd / s;
                    e.vy *= e.spd / s;
                }
                e.x += e.vx * f;
                e.y += e.vy * f;
                if e.mode == 1 {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.mode = 0;
                        for k in -1..=1 {
                            self.eshot(e.x, e.y, a + k as f32 * 0.3, 1.4, Elem::Ice);
                        }
                    }
                } else {
                    let r = if f < 1.0 { e.rate * 2 } else { e.rate };
                    if e.t % r == 0 && d < 150.0 {
                        e.mode = 1;
                        e.timer = 24;
                    }
                }
            }
            EK::Beetle => {
                if e.mode == 1 {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.mode = 0;
                    }
                    return;
                }
                if d < 110.0 {
                    e.vx = a.cos() * e.spd;
                    e.vy = a.sin() * e.spd;
                } else {
                    self.wander_frost(e);
                }
                let (hx, hy) = self.move_box(&mut e.x, &mut e.y, e.w, e.h, e.vx * f, e.vy * f);
                if hx || hy {
                    e.turn = 0;
                }
            }
            EK::Wyrm => self.upd_wyrm(e, f, d, a),
            _ => {}
        }
    }
    fn wander_frost(&mut self, e: &mut Enemy) {
        e.turn -= 1;
        if e.turn <= 0 {
            let a = self.rng.irange(0, 7) as f32 * PI / 4.0;
            e.vx = a.cos() * e.spd;
            e.vy = a.sin() * e.spd;
            e.turn = self.rng.irange(50, 130);
        }
    }

    fn upd_wyrm(&mut self, e: &mut Enemy, f: f32, d: f32, a: f32) {
        let angry = e.hp < frost_stats(EK::Wyrm).unwrap().0 * 0.5;
        if angry && e.gen_id == 0 {
            // Second phase (gen_id is free on the wyrm, so it marks the phase).
            e.gen_id = 1;
            self.show_msg("THE WYRM SHRIEKS! ICE BEETLES CRAWL OUT OF THE DRIFTS.");
            self.sfx(Sfx::Roar);
            for dx in [-50.0, 50.0] {
                let (x, y) = ((e.x + dx).clamp(30.0, self.room_wf() - 30.0), e.y + 20.0);
                let mut b = self.make_enemy(EK::Beetle, x, y, THEME_FROST);
                b.spawn = 30;
                self.enemies.push(b);
            }
        }
        e.timer -= 1;
        match e.mode {
            W_ROAM => {
                e.vx = a.cos() * e.spd;
                e.vy = a.sin() * e.spd;
                self.move_box(&mut e.x, &mut e.y, e.w, e.h, e.vx * f, e.vy * f);
                let limit = if angry { -110 } else { -150 };
                if e.timer <= limit {
                    if d < 130.0 {
                        e.mode = W_REAR;
                        e.timer = 36;
                        e.vx = 0.0;
                        e.vy = 0.0;
                        self.float("!", e.x - 2.0, e.y - 40.0, rgb(0xa4e4fc));
                    } else {
                        self.wyrm_dive(e);
                    }
                }
            }
            W_REAR => {
                if e.timer <= 0 {
                    e.mode = W_BREATH;
                    e.timer = if angry { 60 } else { 48 };
                    // Lock the breath's aim when it starts.
                    e.kbx = 0.0;
                    e.kby = 0.0;
                    e.vx = a.cos() * 0.01;
                    e.vy = a.sin() * 0.01;
                    self.sfx(Sfx::Freeze);
                }
            }
            W_BREATH => {
                let aim = e.vy.atan2(e.vx);
                if e.timer % 3 == 0 {
                    let sway = (e.timer as f32 * 0.25).sin() * 0.45;
                    let (mx, my) = (e.x + aim.cos() * 18.0, e.y - 6.0 + aim.sin() * 12.0);
                    self.eshot_x(mx, my, aim + sway, 2.0, Elem::Ice, Shot::Orb, 2.5, 2.0, 70);
                }
                if e.timer <= 0 {
                    self.wyrm_dive(e);
                }
            }
            W_DAZED => {
                if e.timer % 20 == 0 {
                    self.embers(e.x, e.y - 12.0, 2, 0.6);
                }
                if e.timer <= 0 {
                    e.mode = W_ROAM;
                    e.timer = 0;
                    e.touch = 3;
                }
            }
            W_DIVE => {
                if e.timer % 4 == 0 {
                    self.snow_puff(e.x, e.y + e.h / 2.0, 3);
                }
                if e.timer <= 0 {
                    e.mode = W_UNDER;
                    e.timer = if angry { 80 } else { 100 };
                }
            }
            W_UNDER => {
                // A mound of snow races toward the mage.
                let s = 1.3 * f;
                self.move_box(&mut e.x, &mut e.y, e.w, e.h, a.cos() * s, a.sin() * s);
                if e.timer % 5 == 0 {
                    self.snow_puff(e.x, e.y + e.h / 2.0, 2);
                }
                if e.timer <= 0 || d < 6.0 {
                    e.mode = W_RISE;
                    e.timer = DIVE_T;
                    let n = if angry { 12 } else { 8 };
                    for i in 0..n {
                        let b = i as f32 * PI * 2.0 / n as f32;
                        self.eshot_x(e.x, e.y, b, 1.5, Elem::Ice, Shot::Orb, 2.5, 2.0, 90);
                    }
                    self.snow_puff(e.x, e.y, 16);
                    self.shake = 10;
                    self.sfx(Sfx::Quake);
                    if d < 26.0 {
                        let dmg = self.frost_ward(3, Elem::Ice);
                        self.hurt_from(dmg, e.x, e.y);
                    }
                }
            }
            W_RISE => {
                if e.timer <= 0 {
                    e.mode = W_ROAM;
                    e.timer = 0;
                    e.touch = 3;
                }
            }
            _ => e.mode = W_ROAM,
        }
    }
    fn wyrm_dive(&mut self, e: &mut Enemy) {
        e.mode = W_DIVE;
        e.timer = DIVE_T;
        e.touch = 0;
        self.sfx(Sfx::Quake);
    }
    fn snow_puff(&mut self, x: f32, y: f32, n: i32) {
        for _ in 0..n {
            let (vx, vy) = (self.rng.range(-0.8, 0.8), self.rng.range(-1.2, -0.2));
            let c = if self.rng.f() < 0.5 { WHITE } else { rgb(0xc4ecfc) };
            let ox = self.rng.range(-8.0, 8.0);
            self.part(x + ox, y, vx, vy, 24, c, 2, PK::Dot);
        }
    }

    // ------------------------------------------------------------ drawing
    /// Draws Frostmarch creatures (always handles its own kinds, with code-drawn fallbacks).
    pub(super) fn draw_frost(&self, scr: &mut Screen, e: &Enemy) -> bool {
        if !is_frost_kind(e.k) {
            return false;
        }
        let shadow = |scr: &mut Screen, r: i32, alpha: f32| scr.blend_ellipse(e.x as i32, (e.y + e.h / 2.0) as i32, r, 2, BLACK, alpha);
        match e.k {
            EK::Wolf => {
                shadow(scr, 7, 0.3);
                let forced = if e.mode == 1 || e.mode == 2 { Some("attack") } else { None };
                if !self.draw_creature_hd(scr, e, "enemy_snow_wolf", forced, 0.0, false, Tint::None) {
                    self.frost_fallback(scr, e, rgb(0xe4ecf4), rgb(0x7888a0));
                }
            }
            EK::Yeti => {
                shadow(scr, 10, 0.35);
                let forced = if e.mode == 1 { Some("attack") } else { None };
                if !self.draw_creature_hd(scr, e, "enemy_yeti", forced, 0.0, false, Tint::None) {
                    self.frost_fallback(scr, e, rgb(0xf4f4fc), rgb(0x5878a0));
                }
                if e.mode == 1 && e.timer > 8 {
                    // The snowball held overhead.
                    scr.disc(e.x as i32, (e.y - e.h / 2.0 - 8.0) as i32, 4, WHITE);
                }
            }
            EK::Wraith => {
                scr.blend_ellipse(e.x as i32, (e.y + e.h / 2.0 + 6.0) as i32, 5, 2, BLACK, 0.2);
                let forced = if e.mode == 1 { Some("attack") } else { None };
                let bob = (e.t as f32 * 0.08).sin().round();
                if !self.draw_creature_hd(scr, e, "enemy_frost_wraith", forced, bob, true, Tint::None) {
                    self.frost_fallback(scr, e, rgb(0xa4e4fc), rgb(0x3c78a8));
                }
            }
            EK::Beetle => {
                shadow(scr, 7, 0.3);
                let forced = if e.mode == 1 { Some("shell") } else { None };
                if !self.draw_creature_hd(scr, e, "enemy_ice_beetle", forced, 0.0, false, Tint::None) {
                    self.frost_fallback(scr, e, rgb(0x78c8ec), rgb(0x1c3c5c));
                }
            }
            EK::Wyrm => self.draw_wyrm(scr, e),
            _ => {}
        }
        if e.st.frozen() {
            bosses::draw_ice_block(scr, e.x, e.y, e.w, e.h, e.st.encase(), self.frame);
        }
        if e.st.burning() {
            bosses::draw_flames(scr, e.x, e.y, e.w, e.h, e.st.flame_scale(), self.frame, e.id);
        }
        true
    }
    fn frost_fallback(&self, scr: &mut Screen, e: &Enemy, body: u32, dark: u32) {
        let c = if e.flash > 0 && self.frame % 4 < 2 { WHITE } else { body };
        let (x, y) = (e.x as i32, e.y as i32);
        let (w, h) = (e.w as i32, e.h as i32);
        scr.fill(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, dark);
        scr.fill(x - w / 2, y - h / 2, w, h, c);
        scr.fill(x - 2, y - h / 2 + 2, 1, 1, BLACK);
        scr.fill(x + 2, y - h / 2 + 2, 1, 1, BLACK);
    }
    fn draw_wyrm(&self, scr: &mut Screen, e: &Enemy) {
        let sheet = self.art.sheet("enemy_frost_wyrm");
        let flip = self.pl.x < e.x;
        let fx = if e.flash > 0 && self.frame % 4 < 2 {
            Tint::Mix(WHITE, 0.75)
        } else if e.mode == W_DAZED {
            Tint::Mix(rgb(0xfc9838), 0.25)
        } else {
            Tint::None
        };
        let feet = e.y + e.h / 2.0;
        // Burrow frames run from fully up to only the back ridge showing.
        let burrow = |p: f32| -> Option<(&Sprite, (i32, i32))> {
            let sh = sheet?;
            let an = sh.anim("burrow")?;
            let i = ((p * an.frames.len() as f32) as usize).min(an.frames.len() - 1);
            Some((&an.frames[i], sh.cell))
        };
        let pick: Option<(&Sprite, (i32, i32))> = match e.mode {
            W_UNDER => burrow(1.0),
            W_DIVE => burrow(1.0 - e.timer.max(0) as f32 / DIVE_T as f32),
            W_RISE => burrow(e.timer.max(0) as f32 / DIVE_T as f32),
            _ => sheet.and_then(|sh| {
                let name = if matches!(e.mode, W_REAR | W_BREATH) { "attack" } else { "idle" };
                let an = sh.anim(name).or_else(|| sh.anim("idle"))?;
                let img = if e.mode == W_DAZED { &an.frames[0] } else { an.at(e.t as u32) };
                Some((img, sh.cell))
            }),
        };
        if e.mode != W_UNDER {
            scr.blend_ellipse(e.x as i32, feet as i32, 22, 4, BLACK, 0.3);
        }
        match pick {
            Some((img, cell)) => scr.spr_hd_anchor(img, e.x, feet + 2.0, cell.0 / 2, cell.1 - 2, flip, fx),
            None => {
                // Code-drawn fallback: a coiled pale serpent, or a mound while under.
                let (x, y) = (e.x as i32, feet as i32);
                if e.mode == W_UNDER {
                    scr.disc(x, y - 3, 7, rgb(0xe4ecf4));
                    scr.fill(x - 6, y - 4, 12, 1, rgb(0xa4b4c8));
                } else {
                    let c = if e.flash > 0 { WHITE } else { rgb(0xc4ecfc) };
                    for k in 0..5 {
                        let a = k as f32 * 1.2 + e.t as f32 * 0.05;
                        scr.disc(x + (a.cos() * 10.0) as i32, y - 10 + (a.sin() * 5.0) as i32, 6, c);
                    }
                    scr.disc(x + if flip { -12 } else { 12 }, y - 22, 6, rgb(0xa4e4fc));
                }
            }
        }
        if e.mode == W_DAZED {
            for i in 0..3 {
                let a = self.frame as f32 * 0.15 + i as f32 * 2.1;
                scr.pset(e.x as i32 + (a.cos() * 10.0) as i32, (e.y - 34.0) as i32 + (a.sin() * 3.0) as i32, rgb(0xfce040));
            }
        }
        if e.mode == W_REAR && (e.timer / 4) % 2 == 0 {
            // The throat glows just before the breath (the moment to answer with fire).
            let mx = e.x + if flip { -16.0 } else { 16.0 };
            scr.blend_disc(mx as i32, (e.y - 14.0) as i32, 5, rgb(0xa4e4fc), 0.5);
        }
    }

    // ------------------------------------------------------------ self-test helpers
    /// Indices of the Frostmarch areas.
    pub fn debug_frost_rooms(&self) -> Vec<usize> {
        self.rooms.iter().filter(|r| in_frostmarch(r)).map(|r| r.i).collect()
    }
    /// The main-world area leading into the Frostmarch and the logic y of that doorway.
    pub fn debug_frost_gate(&self) -> Option<(usize, f32)> {
        let r = self.rooms.iter().find(|r| !in_frostmarch(r) && r.links.iter().any(|l| in_frostmarch(&self.rooms[l.to])))?;
        let l = r.links.iter().find(|l| in_frostmarch(&self.rooms[l.to]))?;
        Some((r.i, (HUD + (l.seg as i32 * RR as i32 + 6) * TS + 8) as f32))
    }
    /// Spawn a Frostmarch monster in the current room.
    pub fn debug_frost_spawn(&mut self, kind: &str, x: f32, y: f32) -> u32 {
        let k = match kind {
            "Wolf" => EK::Wolf,
            "Yeti" => EK::Yeti,
            "Wraith" => EK::Wraith,
            _ => EK::Beetle,
        };
        let mut e = self.make_enemy(k, x, y, THEME_FROST);
        e.spawn = 0;
        let id = e.id;
        self.enemies.push(e);
        id
    }
    pub fn debug_area_song(&self) -> String {
        format!("{:?}", self.area_song())
    }
    pub fn debug_theme_name(&self) -> &'static str {
        self.themes[self.cur_room().theme.min(self.themes.len() - 1)].name
    }
    pub fn debug_charms(&self) -> u8 {
        self.s.charms
    }
    pub fn debug_frost_ward(&self, dmg: i32) -> i32 {
        self.frost_ward(dmg, Elem::Ice)
    }
}
