//! What grows on the floor of the sea round Atlantis: its rocks, crusted
//! over; coral of six kinds; kelp; giant clams with their pearls; and, down
//! in the trench, the chimneys of the deep and the plants that light it.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::city::{PEARL, round};
use super::looks::{coral, nacre, stone, swaying};
use super::{WARM, Yard};
use crate::game::shapes::{ball, curve, rope, surface, tube};
use motorust_engine::geometry::{fbm, random01};

const CORALS: [Color; 8] = [
    Color::srgb(0.86, 0.33, 0.3),
    Color::srgb(0.93, 0.52, 0.24),
    Color::srgb(0.6, 0.33, 0.66),
    Color::srgb(0.9, 0.73, 0.36),
    Color::srgb(0.88, 0.42, 0.58),
    Color::srgb(0.3, 0.6, 0.62),
    Color::srgb(0.86, 0.8, 0.68),
    Color::srgb(0.42, 0.42, 0.74),
];
const WEED: [Color; 3] = [
    Color::srgb(0.2, 0.38, 0.17),
    Color::srgb(0.42, 0.46, 0.17),
    Color::srgb(0.36, 0.25, 0.14),
];
const ROCK: Color = Color::srgb(0.44, 0.41, 0.4);
const CHIMNEY: Color = Color::srgb(0.27, 0.24, 0.25);
/// What shines in the dark (as bright as it is seen).
const SHINING: [Color; 4] = [
    Color::srgb(0.35, 0.95, 0.95),
    Color::srgb(0.55, 0.5, 1.0),
    Color::srgb(0.98, 0.45, 0.8),
    Color::srgb(0.5, 1.0, 0.6),
];
const EMBER: Color = Color::srgb(1.0, 0.46, 0.16);

fn coral_color(chance: f32) -> Color {
    CORALS[(chance * CORALS.len() as f32) as usize % CORALS.len()]
}

impl Yard<'_> {
    /// A rock `tall` metres high, half as wide again, coral crusting it.
    pub(super) fn rock(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 19 + n);
        let own = 40.0 * random(0);
        let wide = Vec2::new(0.62 + 0.3 * random(1), 0.62 + 0.3 * random(2)) * tall;
        let lumps = |u: f32, v: f32| {
            let way = Vec2::from_angle(TAU * u) * (PI * v).sin();
            let on = way * 1.5 + Vec2::new(own + 2.4 * v, own - 1.9 * v);
            fbm(on, 2) + 0.45 * fbm(on * 3.1, 2)
        };
        let at = |u: f32, v: f32| {
            let up = PI * (0.18 + 0.82 * v);
            let far = 0.55 + 0.72 * lumps(u, v);
            let way = round(TAU * u, up.sin() * far);
            foot + Vec3::new(way.x * wide.x, 0.0, way.z * wide.y)
                + Vec3::Y * tall * (0.42 - 0.62 * up.cos() * far)
        };
        let (crust, other) = (coral_color(random(3)), coral_color(random(4)));
        let plot = self.plot(foot);
        surface(&mut plot.solid, (22, 13), at, |u, v| {
            let lump = lumps(u, v);
            let on = ((lump - 0.7) * 5.0).clamp(0.0, 1.0) * (1.6 * v).min(1.0);
            let color = if (6.0 * u + 9.0 * v + own).sin() > 0.2 {
                crust
            } else {
                other
            };
            stone(ROCK)
                .shaded(0.5 + 0.75 * lump)
                .mixed(color, 0.75 * on)
        });
        // Coral on its back.
        for k in 0..3 {
            let (u, v) = (random(k + 10), 0.72 + 0.22 * random(k + 20));
            let spot = at(u, v) - 0.03 * tall * Vec3::Y;
            self.coral(spot, tall * (0.22 + 0.2 * random(k + 30)), seed * 3 + k);
        }
    }

    /// A coral, `tall` metres high, of one of six kinds.
    pub(super) fn coral(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 11 + n);
        let color = coral_color(random(0));
        let pale = color.mix(&PEARL, 0.55);
        let turn = TAU * random(1);
        match (random(2) * 6.0) as u32 {
            // Staghorn: branches, and branches off them.
            0 => {
                for k in 0..7 {
                    let own = |n: u32| random(40 + 7 * k + n);
                    let way = turn + TAU * (k as f32 + 0.6 * own(0)) / 7.0;
                    let lean = 0.35 + 0.45 * own(1);
                    let high = tall * (0.65 + 0.35 * own(2));
                    let at = |t: f32| {
                        foot + round(way, lean * high * t.powf(0.7)) + Vec3::Y * (high * t - 0.2)
                    };
                    let line: Vec<Vec3> = (0..=5).map(|s| at(s as f32 / 5.0)).collect();
                    let plot = self.plot(foot);
                    let thick = |t: f32| tall * (0.055 - 0.032 * t);
                    rope(&mut plot.solid, &line, 6, thick, |t| {
                        coral(color).mixed(pale, (3.0 * t - 1.9).clamp(0.0, 1.0))
                    });
                    for twig in 0..3 {
                        let from = at(0.4 + 0.2 * twig as f32);
                        let side = way + if twig % 2 == 0 { 0.9 } else { -0.9 };
                        let far = 0.2 * tall * (1.2 - 0.2 * twig as f32);
                        let line = curve(
                            &[
                                from,
                                from + round(side, 0.6 * far) + Vec3::Y * 0.35 * far,
                                from + round(side, 0.8 * far) + Vec3::Y * 1.2 * far,
                            ],
                            3,
                        );
                        let thick = |t: f32| tall * (0.034 - 0.018 * t);
                        rope(&mut plot.solid, &line, 5, thick, |t| {
                            coral(color).mixed(pale, (2.0 * t - 1.0).clamp(0.0, 1.0))
                        });
                    }
                }
            }
            // A fan, flat, its veins spreading from its foot.
            1 => {
                let across = round(turn, 1.0);
                let out = round(turn + PI / 2.0, 1.0);
                let at = |u: f32, v: f32| {
                    let fan = (2.0 * u - 1.0) * 1.15;
                    let edge = 1.0 - 0.1 * (fan * 13.0).sin().abs() - 0.12 * fan * fan;
                    let far = v * edge * tall;
                    foot + across * fan.sin() * far
                        + Vec3::Y * fan.cos() * far
                        + out * 0.1 * tall * (fan * 3.0 + v * 4.0).sin() * v
                };
                let paint = |u: f32, v: f32| {
                    let vein = ((2.0 * u - 1.0) * 21.0).cos().abs().powf(0.4);
                    coral(color)
                        .mixed(pale, v.powi(6))
                        .shaded(1.2 - 0.55 * vein)
                };
                let plot = self.plot(foot);
                surface(&mut plot.solid, (30, 8), at, paint);
                surface(&mut plot.solid, (30, 8), |u, v| at(1.0 - u, v), paint);
                let stalk = [foot - 0.3 * Vec3::Y, foot + 0.12 * tall * Vec3::Y];
                tube(
                    &mut plot.solid,
                    &stalk,
                    0.05 * tall,
                    0.035 * tall,
                    coral(color),
                );
            }
            // Brain coral: humps in folds.
            2 => {
                for k in 0..3 {
                    let own = |n: u32| random(40 + 7 * k + n);
                    let size = tall * (0.38 + 0.3 * own(0));
                    let middle = foot + round(turn + TAU * k as f32 / 3.0, 0.45 * tall * own(1));
                    let folds = |u: f32, v: f32| {
                        let wave = (3.0 * (TAU * u).sin() + 14.0 * v + own(2) * 9.0).sin();
                        ((TAU * u * 9.0) + 2.4 * wave).sin()
                    };
                    let plot = self.plot(foot);
                    surface(
                        &mut plot.solid,
                        (36, 10),
                        |u, v| {
                            let up = -0.3 + (PI / 2.0 + 0.3) * v;
                            let far = size * (1.0 + 0.035 * folds(u, v) * up.cos());
                            middle
                                + round(TAU * u, far * up.cos())
                                + Vec3::Y * 0.78 * far * up.sin()
                        },
                        |u, v| coral(color).shaded(0.85 + 0.3 * folds(u, v)),
                    );
                }
            }
            // Tables, one over another, on a stem.
            3 => {
                for k in 0..3 {
                    let own = |n: u32| random(40 + 7 * k + n);
                    let high = tall * (0.35 + 0.28 * k as f32);
                    let wide = tall * (0.75 - 0.17 * k as f32) * (0.8 + 0.4 * own(0));
                    let middle = foot + round(turn + 2.4 * k as f32, 0.16 * tall * own(1));
                    let edge = |u: f32| 1.0 + 0.09 * (TAU * u * 5.0 + own(2) * 9.0).sin();
                    let plot = self.plot(foot);
                    surface(
                        &mut plot.solid,
                        (24, 7),
                        |u, v| {
                            // (Up under it, round its lip, and back in over it.)
                            let (far, up) = match v {
                                _ if v < 0.55 => ((v / 0.55).powf(1.3), 0.13 * v / 0.55),
                                _ => (1.0 - (v - 0.55) / 0.45, 0.16 + 0.03 * (v - 0.55) / 0.45),
                            };
                            middle
                                + round(TAU * u, wide * far * edge(u))
                                + Vec3::Y * (high + (up - 0.16) * wide)
                        },
                        |u, v| {
                            let lip = 1.0 - ((v - 0.55) * 7.0).abs().min(1.0);
                            coral(color)
                                .mixed(pale, lip)
                                .shaded(0.8 + 0.25 * (TAU * u * 14.0).sin().abs())
                        },
                    );
                    let stem = [
                        middle.with_y(foot.y - 0.3),
                        middle + Vec3::Y * (high - 0.1 * wide),
                    ];
                    tube(
                        &mut plot.solid,
                        &stem,
                        0.09 * tall,
                        0.12 * tall,
                        coral(color),
                    );
                }
            }
            // Organ pipes: a cluster of open tubes.
            4 => {
                for k in 0..11 {
                    let own = |n: u32| random(40 + 7 * k + n);
                    let far = 0.3 * tall * (k as f32 / 11.0).sqrt();
                    let way = round(turn + 2.4 * k as f32, 1.0);
                    let high = tall * (1.0 - 0.55 * k as f32 / 11.0) * (0.75 + 0.35 * own(0));
                    let wide = tall * (0.07 + 0.03 * own(1));
                    let from = foot + way * far - 0.2 * Vec3::Y;
                    let to = foot + way * far * 1.9 + Vec3::Y * high;
                    let line = curve(&[from, from.lerp(to, 0.5) - way * 0.1 * far, to], 5);
                    let plot = self.plot(foot);
                    rope(
                        &mut plot.solid,
                        &line,
                        9,
                        |t| wide * (0.72 + 0.42 * t * t),
                        |t| coral(color).mixed(pale, t.powi(5)),
                    );
                    let up = (line[5] - line[4]).normalize_or(Vec3::Y);
                    let mouth = [line[5] - up * 0.01, line[5] - up * 0.02 * tall];
                    // (Its dark mouth, a little inside its lip.)
                    rope(
                        &mut plot.solid,
                        &[mouth[1], mouth[0] + up * 0.012 * tall],
                        9,
                        |t| wide * 1.02 * (1.0 - t),
                        |_| coral(color).shaded(0.12),
                    );
                }
            }
            // An anemone: a stout foot, and arms that sway.
            _ => {
                let size = 0.62 * tall;
                let plot = self.plot(foot);
                surface(
                    &mut plot.solid,
                    (18, 6),
                    |u, v| {
                        let far = size * (0.55 - 0.2 * (PI * v).sin()) * (1.0 - v.powi(8));
                        foot + round(TAU * u, far) + Vec3::Y * (0.75 * size * v - 0.2)
                    },
                    |u, _| coral(color).shaded(0.8 + 0.2 * (TAU * u * 9.0).cos()),
                );
                let light = pale.mix(&SHINING[seed as usize % 4], 0.35);
                for arm in 0..22 {
                    let own = |n: u32| random(40 + 5 * arm + n);
                    let far = size * 0.5 * (arm as f32 / 22.0).sqrt();
                    let way = round(turn + 2.4 * arm as f32, 1.0);
                    let long = size * (0.7 + 0.4 * own(0));
                    let from = foot + way * far + Vec3::Y * 0.66 * size;
                    let lean = 0.25 + 1.5 * far / size;
                    let line = curve(
                        &[
                            from,
                            from + (way * 0.5 * lean + Vec3::Y * 0.6) * long,
                            from + (way * lean + Vec3::Y * 0.9) * long,
                        ],
                        4,
                    );
                    let behind = 2.0 * own(1);
                    rope(
                        &mut plot.leafy,
                        &line,
                        4,
                        |t| size * 0.05 * (1.0 - 0.4 * t),
                        |t| swaying(color.mix(&light, t), behind + t, 0.12 * size * t * t),
                    );
                }
            }
        }
    }

    /// Kelp from `foot` up, `tall` metres, waving with the water: stalks,
    /// and leaves up both sides of each.
    pub(super) fn weed(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 17 + n);
        let kind = WEED[(random(0) * 3.0) as usize % 3];
        let plot = self.plot(foot);
        for k in 0..5 {
            let own = |n: u32| random(10 + 9 * k + n);
            let turn = TAU * own(0);
            let at = foot + round(turn, 0.12 * tall.min(16.0) * own(1));
            let high = tall * (0.55 + 0.45 * own(2));
            let behind = 2.0 * own(3) + foot.x * 0.05;
            let stem = |t: f32| {
                let bend = (3.0 * t + turn).sin() * 0.05 + 0.12 * t * t;
                at + Vec3::Y * high * t + Vec3::new(1.0, 0.0, 0.4) * bend * high
            };
            // (As far as it sways, and as long after its foot.)
            let sway = |t: f32| (behind + 2.6 * t, 0.055 * high * t.powf(1.4));
            let line: Vec<Vec3> = (0..=8).map(|s| stem(s as f32 / 8.0)).collect();
            rope(
                &mut plot.leafy,
                &line,
                4,
                |t| 0.11 * (1.0 - 0.6 * t),
                |t| {
                    let (behind, far) = sway(t);
                    swaying(kind.mix(&WEED[1], 0.3 * t), behind, far)
                },
            );
            let leaves = (high / 0.95) as u32;
            for leaf in 1..leaves {
                let t = leaf as f32 / leaves as f32;
                let from = stem(t);
                let (behind, far) = sway(t);
                let way = turn + if leaf % 2 == 0 { 0.4 } else { PI + 0.4 } + 0.5 * own(leaf + 20);
                let long = (0.09 * high).clamp(0.9, 2.3) * (1.15 - 0.6 * t);
                let out = round(way, 1.0);
                let across = out.cross(Vec3::Y) * 0.17 * long;
                let green = kind.mix(&WEED[1], random(leaf + 70 * k)).to_linear();
                let shade = |light: f32| Color::from(green * light).with_alpha(1.0);
                let tip = from + out * long + Vec3::Y * 0.75 * long;
                let middle = from + out * 0.5 * long + Vec3::Y * 0.52 * long;
                let told = |more: f32| Vec2::new(behind + more, far + 0.1 * long * more);
                plot.leafy.shaded_quad(
                    [
                        (from, told(0.0), shade(0.6)),
                        (middle - across, told(0.5), shade(0.95)),
                        (tip, told(1.0), shade(1.35)),
                        (middle + across, told(0.5), shade(0.95)),
                    ],
                    (Vec3::Y - 0.4 * out).normalize(),
                );
            }
        }
    }

    /// A giant clam, open, its pearl lit between its two shells.
    pub(super) fn clam(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 7 + n);
        let turn = TAU * random(0);
        let flesh = [SHINING[1], SHINING[0], CORALS[4]][(random(1) * 3.0) as usize % 3];
        let (out, across) = (round(turn, 1.0), round(turn + PI / 2.0, 1.0));
        for (open, shell) in [(0.12_f32, 0), (1.0, 1)] {
            let lean = Vec3::Y * open.sin() + out * open.cos();
            let over = Vec3::Y * open.cos() - out * open.sin();
            let bulge = if shell == 0 { -1.0 } else { 1.0 };
            let at = |u: f32, v: f32| {
                let fan = (2.0 * u - 1.0) * 1.3;
                let wave = (fan * 11.0).cos();
                let far = v * (1.0 + 0.07 * wave) * tall * 1.15;
                foot + 0.18 * tall * Vec3::Y
                    + across * fan.sin() * far
                    + lean * fan.cos() * far
                    + over * bulge * tall * (0.34 * (PI * v.powf(0.8)).sin() + 0.06 * wave * v)
            };
            let outside = |u: f32, v: f32| {
                let wave = ((2.0 * u - 1.0) * 14.3).cos();
                stone(PEARL)
                    .shaded(0.75 + 0.2 * wave)
                    .mixed(flesh, 0.3 * v.powi(5))
            };
            let inside = |_: f32, v: f32| nacre(PEARL).mixed(flesh, 0.85 * v * v);
            let plot = self.plot(foot);
            // (Which side of it is out turns over with its shell.)
            surface(&mut plot.solid, (26, 7), at, |u, v| match shell {
                0 => inside(u, v),
                _ => outside(u, v),
            });
            surface(
                &mut plot.solid,
                (26, 7),
                |u, v| at(1.0 - u, v),
                |u, v| match shell {
                    0 => outside(u, v),
                    _ => inside(u, v),
                },
            );
        }
        let plot = self.plot(foot);
        let pearl = foot + out * 0.55 * tall + Vec3::Y * 0.42 * tall;
        ball(&mut plot.warm, pearl, Vec3::splat(0.19 * tall), 12, WARM);
    }

    /// A chimney of the deep: crooked spires of crust, embers in their
    /// mouths.
    pub(super) fn vent(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 23 + n);
        for k in 0..4 {
            let own = |n: u32| random(10 + 9 * k + n);
            let turn = TAU * (k as f32 + 0.6 * own(0)) / 4.0;
            let far = if k == 0 { 0.0 } else { 0.2 * tall };
            let high = tall * if k == 0 { 1.0 } else { 0.35 + 0.3 * own(1) };
            let wide = 0.085 * tall * if k == 0 { 1.0 } else { 0.7 };
            let at = foot + round(turn, far) - Vec3::Y;
            let line: Vec<Vec3> = (0..=14)
                .map(|s| {
                    let t = s as f32 / 14.0;
                    let crook = 0.05 * high * (7.0 * t + own(2) * 9.0).sin() * t;
                    at + Vec3::Y * t * (high + 1.0) + round(turn + 2.0 * t, crook)
                })
                .collect();
            let crust = |t: f32| 1.0 + 0.16 * (t * 31.0 + own(3) * 9.0).sin();
            let plot = self.plot(foot);
            rope(
                &mut plot.solid,
                &line,
                9,
                |t| wide * (1.9 - 1.25 * t.powf(0.5)) * crust(t),
                |t| {
                    stone(CHIMNEY)
                        .mixed(
                            Color::srgb(0.72, 0.42, 0.18),
                            0.6 * (t * 17.0).sin().max(0.0),
                        )
                        .shaded(0.6 + 0.4 * crust(t))
                },
            );
            let top = line[14];
            ball(
                &mut plot.shining,
                top,
                Vec3::new(0.6, 0.35, 0.6) * wide,
                8,
                EMBER,
            );
            // What comes out of it, lit from under.
            self.plume(top, 0.75 * high, 0.9 * wide);
        }
    }

    /// Warm water rising from `foot`, `tall` metres.
    fn plume(&mut self, foot: Vec3, tall: f32, wide: f32) {
        let plot = self.plot(foot);
        for turn in 0..3 {
            let across = round(PI * turn as f32 / 3.0, 1.0);
            let line = |t: f32| foot + Vec3::Y * tall * t + Vec3::X * 0.14 * tall * t * t;
            for piece in 0..5 {
                let (a, b) = (piece as f32 / 5.0, (piece + 1) as f32 / 5.0);
                let corner = |x: f32, t: f32| {
                    let half = wide * (0.8 + 2.6 * t);
                    // (The shader's shafts go from their lit end down.)
                    (line(t) + across * x * half, Vec2::new(x, 0.12 + 0.88 * t))
                };
                plot.shafts.quad(
                    [
                        corner(-1.0, a),
                        corner(1.0, a),
                        corner(1.0, b),
                        corner(-1.0, b),
                    ],
                    across.cross(Vec3::Y),
                    Color::linear_rgb(0.42, 0.13, 0.045),
                );
            }
        }
    }

    /// Plants that shine in the dark: curled stalks, a bulb of light at the
    /// tip of each.
    pub(super) fn shining(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 29 + n);
        let light = SHINING[(random(0) * 4.0) as usize % 4];
        let stalk = Color::srgb(0.1, 0.26, 0.28);
        for k in 0..6 {
            let own = |n: u32| random(10 + 9 * k + n);
            let turn = TAU * (k as f32 + 0.5 * own(0)) / 6.0;
            let high = tall * (0.5 + 0.5 * own(1));
            let way = round(turn, 0.32 * high);
            let line = curve(
                &[
                    foot - 0.3 * Vec3::Y,
                    foot + way * 0.35 + Vec3::Y * 0.6 * high,
                    foot + way + Vec3::Y * high,
                    foot + way * 1.65 + Vec3::Y * 0.86 * high,
                ],
                9,
            );
            let behind = 3.0 * own(2);
            let sway = |t: f32| (behind + 1.5 * t, 0.06 * high * t * t);
            let plot = self.plot(foot);
            rope(
                &mut plot.leafy,
                &line,
                5,
                |t| 0.026 * tall * (1.0 - 0.6 * t),
                |t| {
                    let (behind, far) = sway(t);
                    swaying(stalk.mix(&light, 0.5 * t * t), behind, far)
                },
            );
            let (behind, far) = sway(1.0);
            let size = 0.055 * tall * (0.8 + 0.5 * own(3));
            ball(
                &mut plot.shining,
                line[9] - 0.8 * size * Vec3::Y,
                Vec3::new(size, 1.35 * size, size),
                9,
                swaying(light, behind, far),
            );
        }
        let plot = self.plot(foot);
        ball(
            &mut plot.solid,
            foot,
            Vec3::new(0.2, 0.12, 0.2) * tall,
            9,
            stone(stalk),
        );
    }
}
