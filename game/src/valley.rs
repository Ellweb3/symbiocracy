//! The isometric valley: tiles, houses, trees, a strip of sea and wandering people.

use crate::ui::*;
use macroquad::prelude::*;

const N: usize = 9;

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Grass,
    Sand,
    Sea,
    House { h: f32, roof: u8 },
    Tree,
    Garden,
    SeaHouse(usize),
}

struct Person {
    pos: Vec2,
    target: Vec2,
    speed: f32,
    color: Color,
    hop: f32,
}

pub struct Valley {
    tiles: [[Tile; N]; N],
    people: Vec<Person>,
    pub month: usize,
    /// Seaside houses (chapter 2): None = free, Some(true) = the player, Some(false) = a neighbour.
    pub sea: [Option<bool>; 4],
    /// Chapter 3: a ring around some people (chamber members), by person index.
    pub rings: Vec<Option<Color>>,
    time: f32,
    joy: f32,
}

const PLAYER: (usize, usize) = (3, 4);

impl Valley {
    pub fn new(with_sea_houses: bool) -> Self {
        rand::srand(7);
        let mut tiles = [[Tile::Grass; N]; N];
        for (j, row) in tiles.iter_mut().enumerate() {
            for (i, t) in row.iter_mut().enumerate() {
                *t = if i >= N - 2 {
                    Tile::Sea
                } else if i == N - 3 {
                    Tile::Sand
                } else {
                    let r = rand::gen_range(0.0, 1.0);
                    if (i + j) % 3 == 0 && r < 0.55 {
                        Tile::House {
                            h: rand::gen_range(0.45, 0.8),
                            roof: rand::gen_range(0, 3),
                        }
                    } else if r < 0.28 {
                        Tile::Tree
                    } else if r < 0.36 {
                        Tile::Garden
                    } else {
                        Tile::Grass
                    }
                };
            }
        }
        tiles[PLAYER.1][PLAYER.0] = Tile::House { h: 0.7, roof: 9 };
        if with_sea_houses {
            for (n, j) in [1usize, 3, 5, 7].into_iter().enumerate() {
                tiles[j][N - 3] = Tile::SeaHouse(n);
            }
        }
        let palette = [AMBER, SKY, TEAL, INK, Color::new(0.66, 0.32, 0.36, 1.0)];
        let people = (0..26)
            .map(|i| {
                let p = rand_land();
                Person {
                    pos: p,
                    target: rand_land(),
                    speed: rand::gen_range(0.35, 0.8),
                    color: palette[i % palette.len()],
                    hop: rand::gen_range(0.0, 6.0),
                }
            })
            .collect();
        Self {
            tiles,
            people,
            month: 0,
            sea: [None; 4],
            rings: Vec::new(),
            time: 0.0,
            joy: 0.0,
        }
    }

    pub fn people_count(&self) -> usize {
        self.people.len()
    }

    pub fn celebrate(&mut self) {
        self.joy = 1.0;
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.joy = (self.joy - dt * 0.6).max(0.0);
        for p in &mut self.people {
            let d = p.target - p.pos;
            if d.length() < 0.05 {
                p.target = rand_land();
            } else {
                p.pos += d.normalize() * p.speed * dt;
            }
        }
    }

    fn grass(&self) -> Color {
        // Seasons: winter pale, spring fresh, summer deep, autumn ochre.
        let seasons = [
            Color::new(0.80, 0.84, 0.78, 1.0),
            Color::new(0.62, 0.78, 0.52, 1.0),
            Color::new(0.50, 0.70, 0.42, 1.0),
            Color::new(0.78, 0.70, 0.42, 1.0),
        ];
        let m = self.month as f32 + 0.5;
        let s = ((m + 1.0) / 3.0) % 4.0;
        let (a, b) = (
            seasons[s.floor() as usize % 4],
            seasons[(s.floor() as usize + 1) % 4],
        );
        let t = s.fract();
        Color::new(
            a.r + (b.r - a.r) * t,
            a.g + (b.g - a.g) * t,
            a.b + (b.b - a.b) * t,
            1.0,
        )
    }

    pub fn draw(&self, r: Rect, f: &Fonts) {
        let k = dpi();
        // tile width so that the diamond fits the rect with room for houses
        let tw = (r.w / (N as f32 + 0.6)).min((r.h - 30.0 * k) / (N as f32 * 0.5 + 1.2));
        let th = tw / 2.0;
        let ox = r.x + r.w / 2.0;
        let oy = r.y + (r.h - N as f32 * th) / 2.0 + th * 0.55;
        let iso = |i: f32, j: f32| vec2(ox + (i - j) * tw / 2.0, oy + (i + j) * th / 2.0);
        let grass = self.grass();

        // soft ground shadow
        let c = iso(N as f32 / 2.0, N as f32 / 2.0);
        draw_ellipse(
            c.x,
            c.y + th * 0.9,
            tw * N as f32 * 0.55,
            th * N as f32 * 0.42,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.05),
        );

        // ground slab edge
        let (l, b, rr) = (
            iso(0.0, N as f32),
            iso(N as f32, N as f32),
            iso(N as f32, 0.0),
        );
        let depth = th * 0.5;
        draw_triangle(
            l,
            b,
            vec2(b.x, b.y + depth),
            Color::new(0.55, 0.47, 0.36, 1.0),
        );
        draw_triangle(
            l,
            vec2(l.x, l.y + depth),
            vec2(b.x, b.y + depth),
            Color::new(0.55, 0.47, 0.36, 1.0),
        );
        draw_triangle(
            b,
            rr,
            vec2(rr.x, rr.y + depth),
            Color::new(0.45, 0.38, 0.29, 1.0),
        );
        draw_triangle(
            b,
            vec2(b.x, b.y + depth),
            vec2(rr.x, rr.y + depth),
            Color::new(0.45, 0.38, 0.29, 1.0),
        );

        // tiles in painter's order
        for s in 0..(2 * N - 1) {
            for j in 0..N {
                if s < j || s - j >= N {
                    continue;
                }
                let i = s - j;
                let tile = self.tiles[j][i];
                let p = iso(i as f32, j as f32);
                let base = match tile {
                    Tile::Sea => {
                        let w = (self.time * 1.3 + (i + j) as f32 * 0.9).sin() * 0.03;
                        Color::new(0.36 + w, 0.62 + w, 0.70 + w, 1.0)
                    }
                    Tile::Sand | Tile::SeaHouse(_) => Color::new(0.90, 0.83, 0.66, 1.0),
                    Tile::Garden => Color::new(grass.r * 0.86, grass.g * 0.8, grass.b * 0.62, 1.0),
                    _ => grass,
                };
                let shade = if (i + j) % 2 == 0 { 1.0 } else { 0.97 };
                diamond(
                    p,
                    tw,
                    th,
                    Color::new(base.r * shade, base.g * shade, base.b * shade, 1.0),
                );
                if tile == Tile::Garden {
                    for n in 0..3 {
                        let off = (n as f32 - 1.0) * tw * 0.14;
                        draw_line(
                            p.x + off - tw * 0.12,
                            p.y + th * 0.5 + off * 0.5,
                            p.x + off + tw * 0.12,
                            p.y + th * 0.5 + off * 0.5 - th * 0.24,
                            1.2 * k,
                            Color::new(0.35, 0.5, 0.25, 0.7),
                        );
                    }
                }
            }
        }
        // objects + people, sorted by depth
        let mut objs: Vec<(f32, usize, usize, Option<usize>)> = Vec::new();
        for (j, row) in self.tiles.iter().enumerate() {
            for (i, tile) in row.iter().enumerate() {
                if matches!(tile, Tile::House { .. } | Tile::Tree | Tile::SeaHouse(_)) {
                    objs.push((i as f32 + j as f32 + 1.0, i, j, None));
                }
            }
        }
        for (n, p) in self.people.iter().enumerate() {
            objs.push((p.pos.x + p.pos.y, 0, 0, Some(n)));
        }
        objs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, i, j, person) in objs {
            if let Some(n) = person {
                let p = &self.people[n];
                let s = iso(p.pos.x, p.pos.y);
                if let Some(Some(rc)) = self.rings.get(n) {
                    draw_ellipse(
                        s.x,
                        s.y + th * 0.5,
                        tw * 0.16,
                        tw * 0.08,
                        0.0,
                        mix(*rc, grass, 0.55),
                    );
                    draw_ellipse_lines(
                        s.x,
                        s.y + th * 0.5,
                        tw * 0.16,
                        tw * 0.08,
                        0.0,
                        2.0 * k,
                        *rc,
                    );
                }
                let hop = ((self.time * 7.0 + p.hop).sin().abs()) * 2.0 * k * (0.4 + self.joy);
                let rad = tw * 0.07;
                draw_ellipse(
                    s.x,
                    s.y + th * 0.5,
                    rad * 1.2,
                    rad * 0.5,
                    0.0,
                    Color::new(0.0, 0.0, 0.0, 0.15),
                );
                draw_rectangle(
                    s.x - rad * 0.7,
                    s.y + th * 0.5 - rad * 2.6 - hop,
                    rad * 1.4,
                    rad * 2.0,
                    p.color,
                );
                draw_circle(
                    s.x,
                    s.y + th * 0.5 - rad * 3.1 - hop,
                    rad * 0.85,
                    Color::new(0.93, 0.80, 0.68, 1.0),
                );
                continue;
            }
            let p = iso(i as f32, j as f32);
            let center = vec2(p.x, p.y + th / 2.0);
            match self.tiles[j][i] {
                Tile::Tree => {
                    let sway = (self.time * 1.5 + i as f32).sin() * 1.2 * k;
                    draw_ellipse(
                        center.x,
                        center.y,
                        tw * 0.16,
                        th * 0.14,
                        0.0,
                        Color::new(0.0, 0.0, 0.0, 0.12),
                    );
                    draw_rectangle(
                        center.x - tw * 0.02,
                        center.y - th * 0.55,
                        tw * 0.04,
                        th * 0.55,
                        Color::new(0.45, 0.33, 0.22, 1.0),
                    );
                    let g = self.grass();
                    let leaf = Color::new(g.r * 0.55, g.g * 0.72, g.b * 0.55, 1.0);
                    draw_circle(center.x + sway, center.y - th * 0.85, tw * 0.17, leaf);
                    draw_circle(
                        center.x + sway - tw * 0.05,
                        center.y - th * 0.95,
                        tw * 0.09,
                        Color::new(leaf.r * 1.15, leaf.g * 1.12, leaf.b * 1.1, 1.0),
                    );
                }
                Tile::House { h, roof } => {
                    let player = (i, j) == PLAYER;
                    house(
                        center,
                        tw * 0.62,
                        th * 0.62,
                        tw * h * 0.55,
                        roof,
                        player,
                        None,
                    );
                    if player {
                        let bob = (self.time * 2.5).sin() * 3.0 * k;
                        pin(
                            f,
                            vec2(center.x, center.y - tw * h * 0.55 - th * 1.25 + bob),
                            tr("your home", "ваш дом"),
                        );
                    }
                }
                Tile::SeaHouse(n) => {
                    let state = self.sea[n];
                    let roof = match state {
                        None => Color::new(0.80, 0.78, 0.74, 1.0),
                        Some(true) => TEAL,
                        Some(false) => AMBER,
                    };
                    house(
                        center,
                        tw * 0.62,
                        th * 0.62,
                        tw * 0.42,
                        0,
                        false,
                        Some(roof),
                    );
                    if state == Some(true) {
                        let bob = (self.time * 2.5).sin() * 3.0 * k;
                        pin(
                            f,
                            vec2(center.x, center.y - tw * 0.42 - th * 1.25 + bob),
                            tr("you, by the sea", "вы у моря"),
                        );
                    }
                }
                _ => {}
            }
        }
    }
}

fn rand_land() -> Vec2 {
    vec2(
        rand::gen_range(0.3, (N - 3) as f32 + 0.6),
        rand::gen_range(0.3, N as f32 - 0.3),
    )
}

fn diamond(p: Vec2, tw: f32, th: f32, c: Color) {
    let (t, r, b, l) = (
        p,
        vec2(p.x + tw / 2.0, p.y + th / 2.0),
        vec2(p.x, p.y + th),
        vec2(p.x - tw / 2.0, p.y + th / 2.0),
    );
    draw_triangle(t, r, b, c);
    draw_triangle(t, b, l, c);
}

/// An isometric box with a pitched roof; `c` is the footprint center.
fn house(c: Vec2, w: f32, h: f32, height: f32, roof: u8, player: bool, roof_color: Option<Color>) {
    let walls = Color::new(0.97, 0.94, 0.88, 1.0);
    let left = Color::new(0.86, 0.82, 0.75, 1.0);
    let roofs = [
        Color::new(0.72, 0.36, 0.26, 1.0),
        Color::new(0.45, 0.42, 0.40, 1.0),
        Color::new(0.62, 0.48, 0.30, 1.0),
    ];
    let rc = roof_color.unwrap_or(if player {
        TEAL
    } else {
        roofs[roof as usize % 3]
    });
    let (l, b, r) = (
        vec2(c.x - w / 2.0, c.y),
        vec2(c.x, c.y + h / 2.0),
        vec2(c.x + w / 2.0, c.y),
    );
    let up = vec2(0.0, -height);
    draw_ellipse(
        c.x + w * 0.1,
        c.y + h * 0.3,
        w * 0.6,
        h * 0.45,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.12),
    );
    // left wall
    draw_triangle(l, b, b + up, left);
    draw_triangle(l, b + up, l + up, left);
    // right wall
    draw_triangle(b, r, r + up, walls);
    draw_triangle(b, r + up, b + up, walls);
    // window
    let wcol = Color::new(0.30, 0.45, 0.52, 0.85);
    let wm = b.lerp(r, 0.5) + up * 0.55;
    draw_rectangle(
        wm.x - w * 0.06,
        wm.y - height * 0.12,
        w * 0.12,
        height * 0.22,
        wcol,
    );
    // roof: ridge along the l→r diagonal offset
    let top = c + vec2(0.0, -h / 2.0) + up;
    let ridge_l = (l + up).lerp(top, 0.5) + vec2(0.0, -height * 0.45);
    let ridge_r = (b + up).lerp(r + up, 0.5) + vec2(0.0, -height * 0.45);
    let dark = Color::new(rc.r * 0.78, rc.g * 0.78, rc.b * 0.78, 1.0);
    draw_triangle(l + up, b + up, ridge_r, dark);
    draw_triangle(l + up, ridge_r, ridge_l, dark);
    draw_triangle(b + up, r + up, ridge_r, rc);
    draw_triangle(l + up, ridge_l, top, rc);
    draw_triangle(top, ridge_l, ridge_r, rc);
    draw_triangle(top, ridge_r, r + up, rc);
}

/// A label pin pointing down at `tip`.
fn pin(f: &Fonts, tip: Vec2, label: &str) {
    let k = dpi();
    draw_triangle(
        tip,
        vec2(tip.x - 7.0 * k, tip.y - 11.0 * k),
        vec2(tip.x + 7.0 * k, tip.y - 11.0 * k),
        TEAL,
    );
    let lw = measure(&f.bold, label, 12.0);
    rrect(
        tip.x - lw / 2.0 - 7.0 * k,
        tip.y - 32.0 * k,
        lw + 14.0 * k,
        20.0 * k,
        6.0 * k,
        TEAL,
    );
    text(
        &f.bold,
        label,
        tip.x - lw / 2.0,
        tip.y - 18.0 * k,
        12.0,
        CARD,
    );
}
