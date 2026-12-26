//! The dragon alive: it breathes, its neck sways, its whiskers stream and its
//! legs swing, all of it slowly; and its head turns to look at the rider as
//! they come, and after them as they pass. What the track goes along stays
//! still.

use std::f32::consts::TAU;

use bevy::camera::visibility::DynamicSkinnedMeshBounds;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;
use motorust_engine::bike::Player;
use motorust_engine::geometry::smoothstep;

/// How far it turns its head from where it looks at rest, to each side, and
/// how far down and up (rad). (No further down: whoever jumps off the peak
/// flies past under its chin.)
pub const TURN: f32 = 1.25;
pub const NOD: (f32, f32) = (-0.28, 0.3);
/// How far off it sees a rider (m), and from what way round behind it, off
/// the one it looks at rest, it has lost them (rad).
const SEES: f32 = 330.0;
const LOST: f32 = 2.75;
/// How soon it is looking where it means to (1/s), and how fast it turns at
/// most (rad/s).
const HASTE: f32 = 2.6;
const FASTEST: f32 = 1.5;
/// Its breath: how much wider it is with it, and how often (rad/s).
const BREATH: (f32, f32) = (0.022, 1.25);
/// How far each way its neck sways, to its sides and up and down (rad), and
/// how fast (rad/s).
const SWAY: (f32, f32) = (0.045, 0.03);
const SWAYS: (f32, f32) = (0.55, 0.83);
/// How far each of its whiskers' joints bends (rad), and how fast (rad/s).
const STREAM: (f32, f32) = (0.085, 1.7);
/// How far its legs swing (rad), and how fast (rad/s).
const SWING: (f32, f32) = (0.07, 0.7);

/// How it is at a moment.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    /// How far round to its left it looks, and how far up (rad).
    pub yaw: f32,
    pub pitch: f32,
    /// The time (s).
    pub now: f32,
}

/// What of it moves, as it is at rest: the bones of its neck from the one
/// that is still on, its head, and each whisker's joints from its root on.
/// Each has its +Z ahead (its head's, where it looks).
#[derive(Clone)]
pub struct Rest {
    pub neck: Vec<Transform>,
    pub head: Transform,
    pub whiskers: Vec<Vec<Transform>>,
}

/// The same at a moment, in the same order.
pub struct Posed {
    pub neck: Vec<Transform>,
    pub head: Transform,
    pub whiskers: Vec<Vec<Transform>>,
}

impl Rest {
    pub fn posed(&self, pose: Pose) -> Posed {
        let looks = (self.head.rotation * Vec3::Z).with_y(0.0).normalize();
        let last = (self.neck.len() - 1) as f32;
        // How a bone `share` of the way along is turned from how it rests.
        let turned = |share: f32| {
            // (Most of a look is its nape's; its throat follows.)
            let bent = 0.4 * smoothstep(0.62, 0.9, share) + 0.6 * smoothstep(0.84, 1.0, share);
            // (And of a nod, more of it: its throat would come down over who
            // jumps past under it.)
            let nods = 0.15 * smoothstep(0.7, 0.92, share) + 0.85 * smoothstep(0.86, 1.0, share);
            // (Nor does it sway where it leaves the riders' side.)
            let free = smoothstep(0.35, 1.0, share);
            let round = SWAYS.0 * pose.now - 2.4 * share;
            let over = SWAYS.1 * pose.now - 3.1 * share;
            let yaw = bent * pose.yaw + SWAY.0 * free * round.sin();
            let pitch = nods * pose.pitch + SWAY.1 * free * over.sin();
            let yaw = Quat::from_rotation_y(yaw);
            let side = yaw * looks.cross(Vec3::Y);
            Quat::from_axis_angle(side, pitch) * yaw
        };
        let breath = BREATH.0 * (BREATH.1 * pose.now).sin();
        let mut neck: Vec<Transform> = Vec::with_capacity(self.neck.len());
        for (k, rest) in self.neck.iter().enumerate() {
            let share = k as f32 / last;
            let turn = turned(share);
            let translation = match (k.checked_sub(1), neck.last()) {
                (Some(before), Some(at)) => {
                    let way = rest.translation - self.neck[before].translation;
                    at.translation + turned((k as f32 - 0.5) / last) * way
                }
                _ => rest.translation,
            };
            // (Its breath goes up it.)
            let late = (BREATH.1 * pose.now - 3.0 * share).sin();
            let wide = 1.0 + BREATH.0 * late * smoothstep(0.35, 0.5, share);
            neck.push(Transform {
                translation,
                rotation: turn * rest.rotation,
                scale: Vec3::new(wide, wide, 1.0),
            });
        }
        let (nape, held) = (self.neck[self.neck.len() - 1], neck[neck.len() - 1]);
        let turn = turned(1.0);
        // (It nods a little as it breathes.)
        let nod = Quat::from_axis_angle(turn * looks.cross(Vec3::Y), 1.2 * breath);
        let head = Transform {
            translation: held.translation + turn * (self.head.translation - nape.translation),
            rotation: nod * turn * self.head.rotation,
            scale: self.head.scale,
        };
        let with_head = head.to_matrix() * self.head.to_matrix().inverse();
        let whiskers = (self.whiskers.iter().enumerate())
            .map(|(which, joints)| {
                let mut posed: Vec<Transform> = Vec::with_capacity(joints.len());
                let mut bend = Quat::IDENTITY;
                for (k, joint) in joints.iter().enumerate() {
                    let at = Transform::from_matrix(with_head * joint.to_matrix());
                    let phase = STREAM.1 * pose.now - 0.75 * k as f32 + 1.9 * which as f32;
                    let more = STREAM.0 * (0.3 + 0.2 * k as f32);
                    let translation = match k.checked_sub(1) {
                        Some(before) => {
                            let way = joint.translation - joints[before].translation;
                            posed[before].translation + bend * with_head.transform_vector3(way)
                        }
                        None => at.translation,
                    };
                    bend *= Quat::from_rotation_y(more * phase.sin())
                        * Quat::from_axis_angle(
                            head.rotation * Vec3::X,
                            0.6 * more * (1.3 * phase).cos(),
                        );
                    posed.push(Transform {
                        translation,
                        rotation: bend * at.rotation,
                        scale: Vec3::ONE,
                    });
                }
                posed
            })
            .collect();
        Posed {
            neck,
            head,
            whiskers,
        }
    }

    /// Where it means to look for `rider`: as at rest if it does not see them.
    pub fn looks_for(&self, rider: Option<Vec3>) -> Vec2 {
        let Some(rider) = rider else {
            return Vec2::ZERO;
        };
        let to = rider - self.head.translation;
        if to.length() > SEES {
            return Vec2::ZERO;
        }
        let looks = self.head.rotation * Vec3::Z;
        let flat = looks.with_y(0.0).normalize();
        let yaw = flat.cross(to).y.atan2(flat.dot(to));
        if yaw.abs() > LOST {
            return Vec2::ZERO;
        }
        let down = |way: Vec3| way.y.atan2(way.with_y(0.0).length());
        Vec2::new(
            yaw.clamp(-TURN, TURN),
            (down(to) - down(looks)).clamp(NOD.0, NOD.1),
        )
    }
}

/// The dragon, and the entities that move, in the order of [`Rest`].
#[derive(Component)]
pub struct Alive {
    rest: Rest,
    neck: Vec<Entity>,
    head: Entity,
    whiskers: Vec<Vec<Entity>>,
    /// Where it is looking, round and up (rad).
    looking: Vec2,
}

/// A leg, hanging from its `hip` (in its own frame) as it rests, swinging.
#[derive(Component)]
pub struct Limb {
    pub rest: Transform,
    pub hip: Vec3,
    pub phase: f32,
}

/// What each corner of a mesh goes with: two of the joints, and how much with
/// the second.
pub type Held = (u16, u16, f32);

/// `mesh`, held by the joints.
pub fn skinned(mesh: Mesh, held: &[Held]) -> Mesh {
    let joints = held.iter().map(|&(a, b, _)| [a, b, 0, 0]).collect();
    let weights: Vec<[f32; 4]> = (held.iter())
        .map(|&(.., share)| [1.0 - share, share, 0.0, 0.0])
        .collect();
    mesh.with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(joints),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
    .with_generated_skinned_mesh_bounds()
    .expect("it has its corners and what holds them")
}

/// Puts it in the world: `skin` over its joints (its neck's, then each
/// whisker's), and with some of its neck's bones, and with its head, what
/// `dress` puts there.
pub fn spawn(
    world: &mut ChildSpawnerCommands,
    rest: Rest,
    skin: Handle<Mesh>,
    material: MeshMaterial3d<StandardMaterial>,
    mut dress: impl FnMut(&mut ChildSpawnerCommands, Option<usize>),
) {
    let inverse: Vec<Mat4> = (rest.neck.iter())
        .chain(rest.whiskers.iter().flatten())
        .map(|joint| joint.to_matrix().inverse())
        .collect();
    let mut joint = |world: &mut ChildSpawnerCommands, at: Transform, which| {
        let mut joint = world.spawn((at, Visibility::default()));
        if let Some(which) = which {
            joint.with_children(|on| dress(on, which));
        }
        joint.id()
    };
    let neck: Vec<Entity> = (rest.neck.iter().enumerate())
        .map(|(k, at)| joint(world, *at, Some(Some(k))))
        .collect();
    let head = joint(world, rest.head, Some(None));
    let whiskers: Vec<Vec<Entity>> = (rest.whiskers.iter())
        .map(|whisker| whisker.iter().map(|at| joint(world, *at, None)).collect())
        .collect();
    let joints: Vec<Entity> = (neck.iter())
        .chain(whiskers.iter().flatten())
        .copied()
        .collect();
    let alive = Alive {
        rest,
        neck,
        head,
        whiskers,
        looking: Vec2::ZERO,
    };
    let dragon = (world.spawn((material, alive, Transform::default(), Visibility::default()))).id();
    // (Its skin with what holds it, at once: it cannot be drawn without.)
    world.commands_mut().queue(move |world: &mut World| {
        let Some(mut poses) = world.get_resource_mut::<Assets<SkinnedMeshInverseBindposes>>()
        else {
            return;
        };
        let inverse_bindposes = poses.add(SkinnedMeshInverseBindposes::from(inverse));
        if let Ok(mut dragon) = world.get_entity_mut(dragon) {
            let bones = SkinnedMesh {
                inverse_bindposes,
                joints,
            };
            dragon.insert((Mesh3d(skin), bones, DynamicSkinnedMeshBounds));
        }
    });
}

/// Moves it.
pub fn live(
    time: Res<Time>,
    mut dragons: Query<(&mut Alive, &InheritedVisibility)>,
    riders: Query<&Transform, (With<Player>, Without<Limb>)>,
    mut parts: Query<&mut Transform, (Without<Player>, Without<Limb>)>,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    for (mut alive, seen) in &mut dragons {
        if !seen.get() {
            continue;
        }
        let eyes = alive.rest.head.translation;
        let nearest = (riders.iter().map(|rider| rider.translation))
            .min_by(|a, b| a.distance(eyes).total_cmp(&b.distance(eyes)));
        let wanted = alive.rest.looks_for(nearest);
        let turn = (wanted - alive.looking) * (1.0 - (-HASTE * dt).exp());
        alive.looking += turn.clamp_length_max(FASTEST * dt);
        let posed = alive.rest.posed(Pose {
            yaw: alive.looking.x,
            pitch: alive.looking.y,
            now,
        });
        let entities = (alive.neck.iter())
            .chain([&alive.head])
            .chain(alive.whiskers.iter().flatten());
        let ways = (posed.neck.into_iter())
            .chain([posed.head])
            .chain(posed.whiskers.into_iter().flatten());
        for (&entity, way) in entities.zip(ways) {
            if let Ok(mut transform) = parts.get_mut(entity) {
                *transform = way;
            }
        }
    }
}

/// Swings its legs.
pub fn swing(time: Res<Time>, mut limbs: Query<(&Limb, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (limb, mut transform) in &mut limbs {
        let round = SWING.1 * now + limb.phase * TAU;
        let turn = Quat::from_rotation_x(SWING.0 * round.sin())
            * Quat::from_rotation_z(0.4 * SWING.0 * (0.7 * round).cos());
        let about = Transform::from_translation(limb.hip)
            * Transform::from_rotation(turn)
            * Transform::from_translation(-limb.hip);
        *transform = limb.rest * about;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rest() -> Rest {
        let neck = (0..40)
            .map(|k| Transform::from_xyz(0.0, 1.5 * k as f32, 0.0))
            .collect();
        let head = Transform::from_xyz(0.0, 64.0, 4.0);
        let whisker = (0..5)
            .map(|k| Transform::from_xyz(3.0 + 4.0 * k as f32, 62.0, 14.0))
            .collect();
        Rest {
            neck,
            head,
            whiskers: vec![whisker],
        }
    }

    #[test]
    fn its_neck_bends_and_is_no_longer_nor_shorter_for_it() {
        let rest = rest();
        for k in 0..20 {
            let posed = rest.posed(Pose {
                yaw: TURN,
                pitch: NOD.0,
                now: 1.7 * k as f32,
            });
            assert_eq!(posed.neck[0].translation, rest.neck[0].translation);
            for (pair, was) in posed.neck.windows(2).zip(rest.neck.windows(2)) {
                let long = pair[0].translation.distance(pair[1].translation);
                let was = was[0].translation.distance(was[1].translation);
                assert!((long - was).abs() < 1e-3);
                // (No bone out of line with the next.)
                let turned = pair[0].rotation.angle_between(pair[1].rotation);
                assert!(turned < 0.35, "{turned}");
            }
            for pair in posed.whiskers[0].windows(2) {
                let long = pair[0].translation.distance(pair[1].translation);
                assert!((long - 4.0).abs() < 1e-3, "{long}");
            }
        }
    }

    #[test]
    fn it_looks_at_who_comes_and_after_them() {
        let rest = rest();
        let head = rest.head.translation;
        for (x, z) in [(0.0, 90.0), (60.0, 60.0), (-60.0, 50.0), (80.0, 30.0)] {
            let rider = Vec3::new(x, 20.0, z);
            let look = rest.looks_for(Some(rider));
            let posed = rest.posed(Pose {
                yaw: look.x,
                pitch: look.y,
                now: 0.0,
            });
            let to = (rider - posed.head.translation).normalize();
            let looks = posed.head.rotation * Vec3::Z;
            assert!(looks.dot(to) > 0.9, "{rider}: {looks}, {to}");
        }
        // Behind it, or far away, as if there were no one.
        for rider in [head - 50.0 * Vec3::Z, head + 500.0 * Vec3::Z] {
            assert_eq!(rest.looks_for(Some(rider)), Vec2::ZERO);
        }
    }
}
