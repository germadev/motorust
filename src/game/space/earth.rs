//! What stands on the Earth: the observatories, the radio telescopes, the
//! rockets on their pads, and behind them the hall they are put together in
//! and the tanks they are filled from.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use crate::game::shapes::curve;

/// How deep the works' feet go into a hillside (m).
const FOOTING: f32 = -24.0;

fn round(turn: f32, out: f32, up: f32) -> Vec3 {
    Vec3::new(turn.cos() * out, up, turn.sin() * out)
}

fn up_at(at: Vec3) -> Transform {
    Transform::from_translation(at)
}

/// An observatory, its dome open to -Z: a round house with a gallery round
/// it, a dome with its shutters drawn aside, and the telescope in it.
pub fn observatory() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let here = Transform::IDENTITY;
    let (wide, deck, dome) = (17.0, 11.6, 16.4);
    // The house: a foot of concrete, its wall, and pilasters round it.
    drum(
        hull,
        here,
        &[(19.4, FOOTING), (18.6, 0.6), (17.6, 1.5), (17.2, 1.5)],
        48,
        |_| CONCRETE,
    );
    drum(hull, here, &[(wide, 1.5), (wide, deck - 1.4)], 48, |_| {
        WHITE
    });
    drum(
        hull,
        here,
        &[
            (wide, deck - 1.4),
            (wide + 0.5, deck - 0.9),
            (wide + 0.5, deck),
        ],
        48,
        |_| GREY,
    );
    for rib in 0..24 {
        let turn = TAU * rib as f32 / 24.0;
        let [low, high] = [1.5, deck - 1.2].map(|up| round(turn, wide + 0.18, up));
        bar(hull, low, high, 0.42, GREY);
    }
    // Two rows of windows between them.
    for (window, low, high) in (0..24).flat_map(|k| [(k, 3.2, 5.0), (k, 7.0, 8.6)]) {
        if (window * 7 + low as i32) % 5 == 0 {
            continue;
        }
        let [a, b] = [0.24, 0.76].map(|t| TAU * (window as f32 + t) / 24.0);
        let corner = |turn: f32, up: f32| (round(turn, wide + 0.05, up), Vec2::ZERO);
        let lit = (window * 5 + low as i32) % 3 != 0;
        let (mesh, color) = match lit {
            true => (&mut work.warm, Color::WHITE),
            false => (&mut work.hull, GLASS),
        };
        let out = round((a + b) / 2.0, 1.0, 0.0);
        mesh.quad(
            [
                corner(a, low),
                corner(b, low),
                corner(b, high),
                corner(a, high),
            ],
            out,
            color,
        );
        // Its frame, and a bar down its middle.
        let on = |turn: f32, up: f32| round(turn, wide + 0.12, up);
        for up in [low, high] {
            bar(&mut work.hull, on(a, up), on(b, up), 0.2, DARK);
        }
        for turn in [a, (a + b) / 2.0, b] {
            bar(&mut work.hull, on(turn, low), on(turn, high), 0.16, DARK);
        }
    }
    let hull = &mut work.hull;
    // The gallery, on brackets, with its railing.
    drum(
        hull,
        here,
        &[
            (wide, 9.2),
            (wide + 2.3, 9.3),
            (wide + 2.3, 9.6),
            (wide, 9.6),
        ],
        48,
        |_| STEEL,
    );
    let walk: Vec<Vec3> = (0..=36)
        .map(|k| round(TAU * k as f32 / 36.0, wide + 2.15, 9.6))
        .collect();
    railing(hull, &walk, STEEL);
    for bracket in 0..24 {
        let turn = TAU * bracket as f32 / 24.0;
        bar(
            hull,
            round(turn, wide, 7.6),
            round(turn, wide + 2.1, 9.25),
            0.2,
            STEEL,
        );
    }
    // The ring its dome turns on.
    drum(
        hull,
        here,
        &[
            (dome + 0.7, deck),
            (dome + 0.7, deck + 1.1),
            (dome, deck + 1.3),
        ],
        48,
        |k| if k == 0 { DARK } else { STEEL },
    );
    // The dome, by its two halves and what is behind its opening: across it,
    // `side` from its middle (rad), and over it, `over` from its front.
    let middle = (deck + 1.0) * Vec3::Y;
    let point = |side: f32, over: f32, out: f32| {
        let ring = out * side.cos();
        middle + Vec3::new(out * side.sin(), ring * over.sin(), -ring * over.cos())
    };
    let gap = 0.2_f32;
    let back = 1.92_f32;
    let pieces = [
        (-FRAC_PI_2, -gap, 0.0, PI, 18, 40),
        (gap, FRAC_PI_2, 0.0, PI, 18, 40),
        (-gap, gap, back, PI, 4, 16),
    ];
    for (from, to, low, high, across, along) in pieces {
        for (out, color) in [(dome, WHITE), (dome - 0.45, DARK)] {
            let inside = out < dome;
            sheet(
                hull,
                (across, along),
                Vec2::new(to - from, high - low) * dome,
                |u, v| {
                    let u = if inside { 1.0 - u } else { u };
                    point(from.lerp(to, u), low.lerp(high, v), out)
                },
                |_, _| color,
            );
        }
    }
    // Its ribs, the rails of its shutters, and the shutters, drawn aside.
    for side in [-1.0, 1.0] {
        for (at, thick) in [(gap, 0.34), (0.55, 0.16), (0.9, 0.16), (1.22, 0.16)] {
            let line: Vec<Vec3> = (0..=30)
                .map(|k| point(side * at, PI * k as f32 / 30.0, dome + 0.12))
                .collect();
            let color = if at == gap { STEEL } else { GREY };
            crate::game::shapes::tube(hull, &line, thick, thick, color);
        }
        let (from, to) = match side > 0.0 {
            true => (gap + 0.03, 2.1 * gap),
            false => (-2.1 * gap, -gap - 0.03),
        };
        sheet(
            hull,
            (5, 26),
            Vec2::new(to - from, back) * dome,
            |u, v| point(from.lerp(to, u), 0.03 + back * v, dome + 0.75),
            |_, _| GREY,
        );
        let edge: Vec<Vec3> = (0..=26)
            .map(|k| {
                point(
                    side * (gap + 0.03),
                    0.03 + back * k as f32 / 26.0,
                    dome + 0.45,
                )
            })
            .collect();
        crate::game::shapes::tube(hull, &edge, 0.4, 0.4, FOIL);
    }
    // The telescope: its fork, its mirror's cell, its open tube and the
    // ring at its end.
    let aim = Vec3::new(0.0, 0.72, -0.69).normalize();
    let pivot = Vec3::new(0.0, deck + 4.6, 0.5);
    let tilted = |along: f32| {
        Transform::from_translation(pivot + aim * along)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, aim))
    };
    drum(
        hull,
        up_at(deck * Vec3::Y),
        &[(6.0, 0.0), (5.6, 1.2), (0.0, 1.2)],
        28,
        |_| DARK,
    );
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(side * 3.7, deck + 0.8, 0.5);
        slab(
            hull,
            up_at(foot + Vec3::Y * 2.1),
            Vec3::new(1.0, 4.6, 3.0),
            ORANGE,
        );
        drum(
            hull,
            Transform::from_translation(pivot + Vec3::X * side * 3.5)
                .with_rotation(Quat::from_rotation_z(-side * FRAC_PI_2)),
            &[(1.3, -0.4), (1.3, 0.9), (0.0, 0.9)],
            20,
            |_| STEEL,
        );
    }
    drum(
        hull,
        tilted(0.0),
        &[
            (0.0, -2.6),
            (2.3, -2.6),
            (3.0, -1.9),
            (3.0, 1.2),
            (2.7, 1.2),
            (2.7, -0.4),
            (0.0, -0.9),
        ],
        28,
        |k| if k > 4 { GLASS } else { WHITE },
    );
    for (along, out) in [(5.4, 2.85), (9.8, 2.7)] {
        drum(
            hull,
            tilted(along),
            &[
                (out - 0.2, 0.0),
                (out, 0.0),
                (out, 0.7),
                (out - 0.2, 0.7),
                (out - 0.2, 0.0),
            ],
            28,
            |_| WHITE,
        );
    }
    for rod in 0..8 {
        let on =
            |turn: f32, out: f32, along: f32| tilted(along).transform_point(round(turn, out, 0.0));
        let turn = TAU * rod as f32 / 8.0;
        let next = turn + TAU / 16.0;
        bar(hull, on(turn, 2.8, 1.1), on(next, 2.75, 5.4), 0.16, STEEL);
        bar(
            hull,
            on(turn + TAU / 8.0, 2.8, 1.1),
            on(next, 2.75, 5.4),
            0.16,
            STEEL,
        );
        bar(hull, on(next, 2.72, 6.0), on(next, 2.6, 9.8), 0.14, STEEL);
        if rod % 2 == 0 {
            bar(hull, on(turn, 2.6, 10.1), on(turn, 0.5, 10.1), 0.1, IRON);
        }
    }
    drum(
        hull,
        tilted(9.4),
        &[(0.0, 0.0), (0.75, 0.0), (0.75, 1.2), (0.0, 1.2)],
        16,
        |_| DARK,
    );
    // Its way in, with a lit door, and what stands on its roof and by it.
    let hull = &mut work.hull;
    let porch = Vec3::new(0.0, 0.0, 18.0);
    slab(
        hull,
        up_at(porch + Vec3::Y * -8.0),
        Vec3::new(9.0, 25.0, 6.0),
        CONCRETE,
    );
    slab(
        hull,
        up_at(porch + Vec3::Y * 4.65),
        Vec3::new(9.6, 0.4, 6.6),
        STEEL,
    );
    slab(
        &mut work.warm,
        up_at(porch + Vec3::new(0.0, 2.0, 3.02)),
        Vec3::new(3.0, 3.0, 0.1),
        Color::WHITE,
    );
    for side in [-3.0, 3.0] {
        slab(
            hull,
            up_at(porch + Vec3::new(side, 5.5, 0.0)),
            Vec3::new(2.0, 1.5, 2.2),
            GREY,
        );
    }
    aerial(
        hull,
        round(2.2, wide + 1.2, 9.6),
        1.2,
        Vec3::new(-0.6, 0.7, 0.8),
    );
    let mast = round(0.7, wide + 0.4, deck);
    bar(hull, mast, mast + 9.0 * Vec3::Y, 0.16, STEEL);
    slab(
        &mut work.red,
        up_at(mast + 9.1 * Vec3::Y),
        Vec3::splat(0.45),
        Color::WHITE,
    );
    work
}

/// How high over its foot a radio telescope's dish turns (m).
pub const AXLE: f32 = 15.8;

/// A radio telescope's foot: concrete, the tower on it and the head its dish
/// turns on.
pub fn dish_foot() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let here = Transform::IDENTITY;
    drum(
        hull,
        here,
        &[(7.2, FOOTING), (6.9, 0.4), (6.2, 1.2), (4.2, 1.2)],
        32,
        |_| CONCRETE,
    );
    lathe(
        hull,
        here,
        &[(4.2, 1.2), (3.3, 3.5), (2.7, 8.0), (2.5, 11.6)],
        (28, 10),
        |_| WHITE,
    );
    // The platform under its head, the head, and its door and its stairs.
    drum(
        hull,
        here,
        &[(2.4, 11.0), (4.1, 11.4), (4.1, 11.7), (2.6, 11.7)],
        28,
        |_| STEEL,
    );
    let walk: Vec<Vec3> = (0..=20)
        .map(|k| round(TAU * k as f32 / 20.0, 4.0, 11.7))
        .collect();
    railing(hull, &walk, STEEL);
    drum(
        hull,
        here,
        &[
            (2.6, 11.7),
            (2.8, 12.4),
            (2.8, 13.6),
            (2.1, 14.6),
            (0.0, 14.6),
        ],
        28,
        |k| if k == 1 { DARK } else { GREY },
    );
    for side in [-1.0, 1.0] {
        slab(
            hull,
            Transform::from_xyz(side * 2.2, 14.6, 0.0),
            Vec3::new(0.9, 3.4, 2.6),
            WHITE,
        );
    }
    let stairs: Vec<Vec3> = (0..=30)
        .map(|k| {
            let t = k as f32 / 30.0;
            round(5.2 * t + 0.4, 3.9 - 0.5 * t, 1.4 + 9.9 * t)
        })
        .collect();
    crate::game::shapes::tube(hull, &stairs, 0.13, 0.13, STEEL);
    let rail: Vec<Vec3> = stairs.iter().map(|at| *at + 1.0 * Vec3::Y).collect();
    crate::game::shapes::tube(hull, &rail, 0.05, 0.05, STEEL);
    for step in stairs.iter().step_by(2) {
        let inner = Vec3::new(step.x * 0.76, step.y, step.z * 0.76);
        bar(hull, inner, *step + Vec3::Y, 0.06, STEEL);
        bar(hull, inner, *step, 0.12, STEEL);
    }
    slab(
        hull,
        Transform::from_xyz(5.6, 2.2, 4.2),
        Vec3::new(2.6, 2.4, 2.2),
        GREY,
    );
    slab(
        &mut work.warm,
        Transform::from_xyz(0.0, 2.6, -3.75),
        Vec3::new(1.2, 2.2, 0.5),
        Color::WHITE,
    );
    work
}

/// A radio telescope's dish about its axle, open to -Z: its bowl of panels,
/// the trusses behind it, its counterweights, and its horn on four legs.
pub fn dish() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    // (Lying on its back, its bowl up, then turned to look at -Z.)
    let looking = Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2));
    let (wide, deep) = (13.5, 4.7);
    let bowl = |far: f32| 0.9 + deep * (far / wide).powi(2);
    let inside: Vec<(f32, f32)> = (0..=9)
        .map(|k| wide * k as f32 / 9.0)
        .map(|far| (far, bowl(far)))
        .rev()
        .collect();
    let back: Vec<(f32, f32)> = inside
        .iter()
        .rev()
        .map(|&(far, up)| (far, up - 0.22))
        .collect();
    lathe(hull, looking, &inside, (64, 20), |v| {
        if v > 0.86 { GREY } else { WHITE }
    });
    lathe(hull, looking, &back, (64, 12), |_| GREY);
    let rim = Transform::from_translation(looking.transform_point(Vec3::Y * bowl(wide)))
        .with_rotation(looking.rotation);
    let edge: Vec<Vec3> = (0..=48)
        .map(|k| rim.transform_point(round(TAU * k as f32 / 48.0, wide, 0.0)))
        .collect();
    crate::game::shapes::tube(hull, &edge, 0.2, 0.2, STEEL);
    // Behind it: trusses out from a hub, tied round.
    let on = |turn: f32, far: f32, up: f32| looking.transform_point(round(turn, far, up));
    drum(
        hull,
        looking,
        &[(0.0, -1.7), (2.2, -1.7), (2.4, 0.6), (1.4, 0.9)],
        24,
        |_| WHITE,
    );
    for k in 0..16 {
        let (turn, next) = (TAU * k as f32 / 16.0, TAU * (k + 1) as f32 / 16.0);
        let chord = [
            (2.2, -1.5),
            (6.0, 0.35),
            (9.6, 2.0),
            (13.0, bowl(13.0) - 0.4),
        ];
        for ends in chord.windows(2) {
            let [a, b] = [ends[0], ends[1]];
            bar(hull, on(turn, a.0, a.1), on(turn, b.0, b.1), 0.17, STEEL);
            bar(
                hull,
                on(turn, a.0, a.1),
                on(turn, b.0, bowl(b.0) - 0.2),
                0.1,
                STEEL,
            );
            bar(hull, on(turn, b.0, b.1), on(next, b.0, b.1), 0.1, STEEL);
        }
    }
    for side in [-1.0, 1.0] {
        let arm = Vec3::new(side * 3.1, 0.0, 0.0);
        bar(hull, arm + Vec3::Z * -0.6, arm + Vec3::Z * 4.6, 0.7, DARK);
        slab(
            hull,
            up_at(arm + Vec3::Z * 5.2),
            Vec3::new(1.5, 2.6, 1.9),
            ORANGE,
        );
    }
    // Its horn, and what it looks at.
    let focus = 9.6;
    for leg in 0..4 {
        let turn = TAU * (leg as f32 + 0.5) / 4.0;
        for way in [-0.05, 0.05] {
            bar(
                hull,
                on(turn + way, 9.0, bowl(9.0)),
                on(turn + 4.0 * way, 0.9, focus),
                0.16,
                STEEL,
            );
        }
    }
    drum(
        hull,
        looking,
        &[
            (0.5, focus - 0.7),
            (1.3, focus - 0.2),
            (1.3, focus + 0.9),
            (0.8, focus + 1.2),
            (0.0, focus + 1.2),
        ],
        20,
        |k| if k == 1 { FOIL } else { WHITE },
    );
    drum(
        hull,
        looking,
        &[(1.0, 0.9), (0.55, 3.6), (0.75, 4.0), (0.0, 3.8)],
        20,
        |_| GREY,
    );
    slab(
        &mut work.red,
        up_at(on(0.0, 0.0, focus + 1.5)),
        Vec3::splat(0.5),
        Color::WHITE,
    );
    work
}

/// A rocket on its pad, its tower at +X: a core with its tank in orange
/// foam, two boosters, and its capsule.
pub fn rocket() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let here = Transform::IDENTITY;
    // The pad, a trench across it, and the mount over it.
    for side in [-1.0, 1.0] {
        boxed(
            hull,
            Vec3::new(-14.0, FOOTING, side * 9.0 - 5.0),
            Vec3::new(14.0, 2.4, side * 9.0 + 5.0),
            CONCRETE,
        );
    }
    boxed(
        hull,
        Vec3::new(-13.8, FOOTING, -4.0),
        Vec3::new(13.8, 0.2, 4.0),
        IRON,
    );
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        boxed(
            hull,
            Vec3::new(x * 4.8 - 0.8, 2.4, z * 5.4 - 0.8),
            Vec3::new(x * 4.8 + 0.8, 5.0, z * 5.4 + 0.8),
            DARK,
        );
    }
    drum(
        hull,
        up_at(Vec3::Y * 5.0),
        &[(3.0, 0.0), (6.6, 0.0), (6.6, 0.9), (3.0, 0.9)],
        8,
        |_| GREY,
    );
    let bell = [
        (0.55, 2.0),
        (0.7, 1.3),
        (1.0, 0.5),
        (1.15, 0.0),
        (1.05, 0.0),
        (0.5, 1.4),
    ];
    for (x, z) in [
        (1.1, 1.1),
        (-1.1, 1.1),
        (-1.1, -1.1),
        (1.1, -1.1),
        (0.0, 4.4),
        (0.0, -4.4),
    ] {
        drum(hull, up_at(Vec3::new(x, 4.2, z)), &bell, 16, |k| {
            if k > 3 { IRON } else { STEEL }
        });
    }
    // The core: its engines' skirt, its tank, the ring between, its upper
    // stage and the shroud round what it carries.
    drum(
        hull,
        here,
        &[
            (2.7, 6.0),
            (2.7, 9.6),
            (2.62, 9.8),
            (2.62, 24.6),
            (2.7, 24.8),
            (2.7, 27.0),
            (2.62, 27.2),
            (2.62, 35.4),
        ],
        36,
        |k| match k {
            0 | 4 | 5 => WHITE,
            _ => FOAM,
        },
    );
    drum(
        hull,
        here,
        &[
            (2.62, 35.4),
            (2.1, 37.6),
            (2.1, 38.4),
            (2.1, 43.6),
            (2.3, 44.6),
        ],
        36,
        |k| match k {
            0 => GREY,
            1 => DARK,
            2 => FROST,
            _ => WHITE,
        },
    );
    lathe(
        hull,
        here,
        &[
            (2.3, 44.6),
            (2.3, 46.8),
            (2.05, 49.0),
            (1.4, 51.2),
            (0.62, 52.7),
        ],
        (36, 12),
        |_| WHITE,
    );
    // The tower that would pull its capsule away.
    drum(
        hull,
        here,
        &[
            (0.62, 52.7),
            (0.34, 53.2),
            (0.34, 55.6),
            (0.44, 55.7),
            (0.05, 57.0),
        ],
        16,
        |k| if k == 1 { ORANGE } else { WHITE },
    );
    for side in [-1.0, 1.0] {
        let beside = up_at(Vec3::Z * side * 4.35);
        drum(
            hull,
            beside,
            &[
                (1.85, 5.6),
                (1.62, 7.4),
                (1.62, 13.0),
                (1.62, 13.4),
                (1.62, 20.0),
                (1.62, 20.4),
                (1.62, 28.4),
            ],
            28,
            |k| if k == 2 || k == 4 { DARK } else { WHITE },
        );
        lathe(
            hull,
            beside,
            &[(1.62, 28.4), (1.4, 30.2), (0.8, 32.0), (0.0, 33.0)],
            (28, 8),
            |_| WHITE,
        );
        for high in [9.0, 26.0] {
            let [a, b] = [2.5, 3.0].map(|far| Vec3::new(0.0, high, side * far));
            bar(hull, a, b, 0.5, STEEL);
        }
        for way in [-1.0, 1.0] {
            let fin = Transform::from_xyz(way * 1.95, 7.2, side * 4.9)
                .with_rotation(Quat::from_rotation_z(way * 0.3));
            slab(hull, fin, Vec3::new(1.3, 2.4, 0.16), GREY);
        }
    }
    // The pipes down its side.
    for turn in [0.35_f32, 2.6] {
        let [low, high] = [8.0, 36.0].map(|up| round(turn, 2.78, up));
        bar(hull, low, high, 0.24, GREY);
    }
    // Its tower: a lattice of steel, its floors, its lift, its arms and the
    // hoses that hang from them, its crane and its lights.
    let foot = Vec3::new(9.6, 2.4, 0.0);
    let half = Vec2::new(2.2, 2.7);
    lattice(hull, foot, (half, half, 54.0), 9, 0.42, RED_STEEL);
    boxed(
        hull,
        foot + Vec3::new(0.2, 0.0, -1.0),
        foot + Vec3::new(1.9, 55.6, 1.0),
        GREY,
    );
    for storey in 1..=9 {
        let up = foot + Vec3::Y * 6.0 * storey as f32;
        boxed(
            hull,
            up - Vec3::new(2.5, 0.12, 3.0),
            up + Vec3::new(2.5, 0.12, 3.0),
            STEEL,
        );
        let corner = |x: f32, z: f32| up + Vec3::new(x * 2.45, 0.12, z * 2.95);
        railing(
            hull,
            &[
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
                corner(-1.0, -1.0),
            ],
            STEEL,
        );
        for z in [-2.7, 2.7] {
            slab(
                &mut work.warm,
                up_at(up + Vec3::new(-2.3, -0.4, z)),
                Vec3::new(0.35, 0.22, 0.5),
                Color::WHITE,
            );
        }
        // An arm at every other storey, a hose under it.
        if storey % 2 == 0 {
            let from = up - Vec3::X * 2.2;
            let ship = if up.y > 37.0 { 2.4 } else { 2.75 };
            let to = Vec3::new(ship, up.y, 0.0);
            for (y, z) in [(0.0, -0.7), (0.0, 0.7), (1.8, -0.7), (1.8, 0.7)] {
                let off = Vec3::new(0.0, y, z);
                bar(hull, from + off, to + off, 0.16, RED_STEEL);
            }
            for k in 0..=3 {
                let at = from.lerp(to, k as f32 / 3.0);
                for z in [-0.7, 0.7] {
                    bar(
                        hull,
                        at + Vec3::Z * z,
                        at + Vec3::new(0.0, 1.8, z),
                        0.1,
                        RED_STEEL,
                    );
                }
            }
            let hose = curve(
                &[
                    from + Vec3::Z * 1.2,
                    from.lerp(to, 0.5) + Vec3::new(0.0, -2.4, 1.2),
                    to + Vec3::new(0.0, -0.4, 0.5),
                ],
                9,
            );
            crate::game::shapes::tube(hull, &hose, 0.16, 0.16, RUBBER);
        }
    }
    let top = foot + Vec3::Y * 54.0;
    boxed(
        hull,
        top + Vec3::new(-0.8, 0.0, -0.8),
        top + Vec3::new(0.8, 3.0, 0.8),
        RED_STEEL,
    );
    bar(
        hull,
        top + Vec3::new(3.0, 3.2, 0.0),
        top + Vec3::new(-8.6, 3.2, 0.0),
        0.5,
        RED_STEEL,
    );
    bar(
        hull,
        top + Vec3::Y * 5.0,
        top + Vec3::new(-8.0, 3.4, 0.0),
        0.12,
        STEEL,
    );
    bar(hull, top + Vec3::Y * 3.0, top + Vec3::Y * 8.0, 0.2, STEEL);
    // Masts against the lightning, two, at the pad's far corners.
    for z in [-12.6, 12.6] {
        let foot = Vec3::new(-12.6, 2.4, z);
        lattice(
            hull,
            foot,
            (Vec2::splat(1.0), Vec2::splat(0.25), 46.0),
            9,
            0.16,
            STEEL,
        );
        slab(
            &mut work.red,
            up_at(foot + Vec3::Y * 46.4),
            Vec3::splat(0.6),
            Color::WHITE,
        );
    }
    slab(
        &mut work.red,
        up_at(top + Vec3::Y * 8.2),
        Vec3::splat(0.7),
        Color::WHITE,
    );
    // Floodlights at the pad's corners, on the rocket.
    for (x, z) in [(-12.4, -7.0), (-12.4, 7.0), (4.0, -12.8), (4.0, 12.8)] {
        let foot = Vec3::new(x, 2.4, z);
        bar(hull, foot, foot + 3.2 * Vec3::Y, 0.24, IRON);
        let lamp =
            Transform::from_translation(foot + 3.6 * Vec3::Y).looking_at(Vec3::Y * 26.0, Vec3::Y);
        slab(hull, lamp, Vec3::new(2.6, 1.2, 0.5), IRON);
        let front = lamp.transform_point(Vec3::NEG_Z * 0.3);
        slab(
            &mut work.warm,
            lamp.with_translation(front),
            Vec3::new(2.3, 0.95, 0.08),
            Color::WHITE,
        );
    }
    work
}

/// The hall the rockets are put together in, its front to +Z, 96 m high.
pub fn hall() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let (wide, deep, tall) = (74.0, 62.0, 96.0);
    boxed(
        hull,
        Vec3::new(-0.5 * wide, FOOTING, -0.5 * deep),
        Vec3::new(0.5 * wide, tall, 0.5 * deep),
        WHITE,
    );
    // Dark bands up its corners and between its doors; the doors, in leaves.
    let front = 0.5 * deep;
    for x in [-36.4, -1.6, 1.6, 36.4] {
        boxed(
            hull,
            Vec3::new(x - 1.4, FOOTING, front),
            Vec3::new(x + 1.4, tall + 1.0, front + 0.8),
            DARK,
        );
    }
    for side in [-1.0, 1.0] {
        for leaf in 0..7 {
            let low = 1.0 + 11.4 * leaf as f32;
            boxed(
                hull,
                Vec3::new(side * 19.0 - 12.0, low, front),
                Vec3::new(
                    side * 19.0 + 12.0,
                    low + 11.0,
                    front + 0.5 + 0.12 * leaf as f32,
                ),
                GREY,
            );
        }
        let sill = Vec3::new(side * 19.0, 84.5, front + 0.4);
        for window in -4..=4 {
            slab(
                &mut work.warm,
                up_at(sill + Vec3::X * window as f32 * 2.6),
                Vec3::new(1.9, 1.5, 0.3),
                Color::WHITE,
            );
        }
        for edge in [-1.0, 1.0] {
            slab(
                &mut work.red,
                up_at(Vec3::new(side * 36.0, tall + 1.6, edge * 30.0)),
                Vec3::splat(1.1),
                Color::WHITE,
            );
        }
    }
    // The low wing beside it, its windows lit, and what is on its roof.
    boxed(
        hull,
        Vec3::new(0.5 * wide, FOOTING, -24.0),
        Vec3::new(0.5 * wide + 46.0, 27.0, 24.0),
        GREY,
    );
    for storey in 0..4 {
        for window in 0..14 {
            if (storey * 5 + window * 3) % 4 == 0 {
                continue;
            }
            let at = Vec3::new(
                0.5 * wide + 3.4 + 3.0 * window as f32,
                5.0 + 5.6 * storey as f32,
                24.1,
            );
            slab(
                &mut work.warm,
                up_at(at),
                Vec3::new(2.0, 1.8, 0.2),
                Color::WHITE,
            );
        }
    }
    for x in [44.0, 56.0, 70.0] {
        slab(
            hull,
            Transform::from_xyz(x, 28.4, -6.0),
            Vec3::new(5.0, 2.8, 4.0),
            STEEL,
        );
    }
    aerial(
        hull,
        Vec3::new(64.0, 27.0, 10.0),
        4.0,
        Vec3::new(0.3, 0.8, 0.6),
    );
    work
}

/// Two great tanks, balls on legs, the pipes from one to the other.
pub fn tanks() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    for side in [-1.0, 1.0] {
        let foot = Vec3::X * side * 8.0;
        drum(
            hull,
            up_at(foot),
            &[(7.4, FOOTING), (7.2, 0.5), (0.0, 0.5)],
            28,
            |_| CONCRETE,
        );
        let middle = foot + 9.0 * Vec3::Y;
        let ball: Vec<(f32, f32)> = (0..=12)
            .map(|k| PI * k as f32 / 12.0 - FRAC_PI_2)
            .map(|up| (6.2 * up.cos(), 6.2 * up.sin()))
            .collect();
        lathe(hull, up_at(middle), &ball, (36, 24), |_| WHITE);
        for leg in 0..8 {
            let turn = TAU * leg as f32 / 8.0;
            let next = turn + TAU / 8.0;
            bar(
                hull,
                foot + round(turn, 6.2, 0.5),
                middle + round(turn, 6.15, 0.0),
                0.5,
                GREY,
            );
            bar(
                hull,
                foot + round(turn, 6.2, 0.9),
                middle + round(next, 6.2, -1.6),
                0.14,
                STEEL,
            );
            bar(
                hull,
                foot + round(next, 6.2, 0.9),
                middle + round(turn, 6.2, -1.6),
                0.14,
                STEEL,
            );
        }
        let walk: Vec<Vec3> = (0..=16)
            .map(|k| middle + round(TAU * k as f32 / 16.0, 1.7, 6.2))
            .collect();
        railing(hull, &walk, STEEL);
        drum(
            hull,
            up_at(middle),
            &[(0.6, 5.9), (0.6, 7.0), (0.0, 7.2)],
            12,
            |_| ORANGE,
        );
    }
    let pipe = curve(
        &[
            Vec3::new(-8.0, 2.8, 0.0),
            Vec3::new(-8.0, 1.6, 3.0),
            Vec3::new(0.0, 1.6, 7.4),
            Vec3::new(8.0, 1.6, 3.0),
            Vec3::new(8.0, 2.8, 0.0),
        ],
        28,
    );
    crate::game::shapes::tube(hull, &pipe, 0.42, 0.42, FROST);
    slab(
        &mut work.red,
        Transform::from_xyz(8.0, 16.6, 0.0),
        Vec3::splat(0.5),
        Color::WHITE,
    );
    work
}
