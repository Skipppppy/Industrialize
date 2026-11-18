use bevy::prelude::*;
use sim::clock::{simulation_tick,world_clock_type};
use crate::AppState;

#[derive(Resource,Default)]
pub(crate) struct simulation_state{
    pub(crate) _clock:world_clock_type,
    pub(crate) _last_tick:simulation_tick,
    pub(crate) _paused:bool,
    pub(crate) _step_requested:bool,
    pub(crate) _tick_advanced:bool,
}

#[derive(SystemSet,Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub(crate) struct simulation_tick_set;

pub(crate) struct simulation_plugin;

impl Plugin for simulation_plugin{
    fn build(&self,_app:&mut App){
        _app.insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<simulation_state>()
            .configure_sets(
                FixedUpdate,
                simulation_tick_set,
            )
            .add_systems(
                FixedUpdate,
                advance_simulation_tick
                    .in_set(simulation_tick_set)
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

fn advance_simulation_tick(
    mut _simulation:ResMut<simulation_state>,
){
    _simulation._tick_advanced=false;

    if _simulation._paused{
        if !_simulation._step_requested{
            return;
        }

        _simulation._step_requested=false;
    }else{
        _simulation._step_requested=false;
    }

    _simulation._last_tick=_simulation._clock.advance();
    _simulation._tick_advanced=true;
}