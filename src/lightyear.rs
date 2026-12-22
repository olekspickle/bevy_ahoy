//! Glue for networking characters with [lightyear](https://github.com/cBournhonesque/lightyear).

use crate::{
    AirJumpState, CharacterController, CharacterControllerState, CharacterLook, DashState,
    WallRunState,
    input::{
        AccumulatedInput, Climbdown, Crane, Crouch, Dash, GlobalMovement, Jump, Mantle, Movement,
        SwimUp, Tac,
    },
    water::WaterState,
};
use bevy_app::{App, Plugin};
use bevy_ecs::prelude::{Add, Commands, On, Query, With};
use lightyear_core::prelude::Interpolated;
use lightyear_inputs_bei::prelude::InputRegistryExt;
use lightyear_prediction::prelude::PredictionAppRegistrationExt;

/// Registers Ahoy's actions and state with lightyear.
///
/// Add it after lightyear's client/server plugins: rollback registration is skipped without them.
pub struct AhoyLightyearPlugin;

impl Plugin for AhoyLightyearPlugin {
    fn build(&self, app: &mut App) {
        app.register_input_action::<Movement>()
            .register_input_action::<GlobalMovement>()
            .register_input_action::<Jump>()
            .register_input_action::<SwimUp>()
            .register_input_action::<Tac>()
            .register_input_action::<Crane>()
            .register_input_action::<Mantle>()
            .register_input_action::<Climbdown>()
            .register_input_action::<Crouch>()
            .register_input_action::<Dash>();
        #[cfg(feature = "pickup")]
        app.register_input_action::<crate::input::PullObject>()
            .register_input_action::<crate::input::DropObject>()
            .register_input_action::<crate::input::ThrowObject>();

        // state isn't replicated, but replays after a rollback must restart from it
        app.local_rollback::<CharacterControllerState>();
        app.local_rollback::<AccumulatedInput>();
        app.local_rollback::<AirJumpState>();
        app.local_rollback::<DashState>();
        app.local_rollback::<WallRunState>();
        app.local_rollback::<WaterState>();
        app.local_rollback::<CharacterLook>();

        app.add_observer(skip_kcc_on_interpolated);
    }
}

/// Interpolated characters follow server state, so the KCC must not move them.
/// Either component can arrive last.
fn skip_kcc_on_interpolated(
    on: On<Add<(CharacterController, Interpolated)>>,
    remotes: Query<(), (With<CharacterController>, With<Interpolated>)>,
    mut commands: Commands,
) {
    if remotes.contains(on.entity) {
        commands.entity(on.entity).remove::<CharacterController>();
    }
}
