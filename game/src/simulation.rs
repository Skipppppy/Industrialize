use bevy::prelude::*;
use sim::clock::{simulation_tick,world_clock_type};
use crate::AppState;

#[derive(Resource)]
pub(crate) struct simulation_state{
    pub(crate) _clock:world_clock_type,
    pub(crate) _last_tick:simulation_tick,
    pub(crate) _paused:bool,
    pub(crate) _step_requested:bool,
    pub(crate) _tick_advanced:bool,
    pub(crate) _speed:f64,
    pub(crate) _requested_speed:Option<f64>,
}

impl Default for simulation_state{
    fn default()->Self{
        Self{
            _clock:world_clock_type::default(),
            _last_tick:simulation_tick::default(),
            _paused:false,
            _step_requested:false,
            _tick_advanced:false,
            _speed:1.0,
            _requested_speed:None,
        }
    }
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
                Update,
                apply_simulation_speed,
            )
            .add_systems(
                FixedUpdate,
                advance_simulation_tick
                    .in_set(simulation_tick_set)
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

fn apply_simulation_speed(
    mut _simulation:ResMut<simulation_state>,
    mut _virtual_time:ResMut<Time<Virtual>>,
){
    if let Some(_speed)=_simulation._requested_speed.take(){
        _virtual_time.set_relative_speed_f64(_speed);
        _simulation._speed=_speed;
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
