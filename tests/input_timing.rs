//! `AccumulatedInput` clearing under 2 fixed ticks per frame, with input written on the first tick
//! only, as a per-tick input source (e.g. rollback networking) would.
use std::time::Duration;

use avian3d::prelude::*;
use bevy::{input::InputPlugin, prelude::*, time::TimeUpdateStrategy};
use bevy_ahoy::{input::AccumulatedInput, prelude::*};
use bevy_enhanced_input::prelude::*;

const HZ: f64 = 60.0;

/// Fixed ticks run this frame, and whether each tick so far started with stale movement.
#[derive(Resource, Default)]
struct Ticks {
    this_frame: u32,
    stale_at_start: Vec<bool>,
}

fn app(timing: AhoyInputTiming) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        InputPlugin,
        AssetPlugin::default(),
        bevy::mesh::MeshPlugin,
        PhysicsPlugins::default(),
        EnhancedInputPlugin,
        AhoyPlugins::default().with_input_timing(timing),
    ))
    .insert_resource(Time::<Fixed>::from_hz(HZ))
    // two fixed ticks per frame
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        2.0 / HZ,
    )))
    .init_resource::<Ticks>()
    .add_systems(PreUpdate, |mut ticks: ResMut<Ticks>| ticks.this_frame = 0)
    .add_systems(
        FixedPreUpdate,
        |mut ticks: ResMut<Ticks>, mut q: Query<&mut AccumulatedInput>| {
            for mut input in &mut q {
                ticks.stale_at_start.push(input.last_movement.is_some());
                if ticks.this_frame == 0 {
                    input.last_movement = Some(Vec2::Y);
                    input.jumped = Some(default());
                }
            }
            ticks.this_frame += 1;
        },
    );
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(40., 1., 40.),
        Transform::from_xyz(0., -0.5, 0.),
    ));
    app.world_mut().spawn((
        CharacterController::default(),
        Collider::cylinder(0.4, 1.8),
        // airborne, so the buffered jump is not consumed
        Transform::from_xyz(0., 50., 0.),
    ));
    app.finish();
    app.cleanup();
    app.update(); // first update has zero delta
    app
}

fn stale_ticks(timing: AhoyInputTiming) -> Vec<bool> {
    let mut app = app(timing);
    for _ in 0..4 {
        app.update();
    }
    app.world_mut()
        .remove_resource::<Ticks>()
        .expect("ticks resource")
        .stale_at_start
}

#[test]
fn per_frame_leaks_movement_into_the_next_tick_of_a_frame() {
    let stale = stale_ticks(AhoyInputTiming::PerFrame);
    assert!(stale.iter().any(|s| *s), "{stale:?}");
}

#[test]
fn per_tick_clears_movement_after_every_tick() {
    let stale = stale_ticks(AhoyInputTiming::PerTick);
    assert!(stale.iter().all(|s| !s), "{stale:?}");
}

#[test]
fn per_tick_ages_buffers_by_fixed_time() {
    let mut app = app(AhoyInputTiming::PerTick);
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let ticks = world.resource::<Ticks>().this_frame;
    let input = world
        .query::<&AccumulatedInput>()
        .single(world)
        .expect("one character");
    let jumped = input
        .jumped
        .as_ref()
        .expect("jump still buffered in the air");
    // written on the frame's first tick, then aged once per tick
    assert_eq!(jumped.elapsed(), Duration::from_secs_f64(1.0 / HZ) * ticks);
}
