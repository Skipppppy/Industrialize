
use bevy::prelude::*;
use sim::clock::{simulation_tick,world_clock_type};
use crate::AppState;

#[derive(Resource)]
pub(crate) struct simulation_state{
    pub(crate) _clock:world_clock_type,
    pub(crate) _last_tick:simulation_tick,
    pub(crate) _paused:bool,
    pub(crate) _speed:f32,
    pub(crate) _step_requested:bool,
}

impl Default for simulation_state{
    fn default()->Self{
        Self{
            _clock:world_clock_type::default(),
            _last_tick:simulation_tick::default(),
            _paused:false,
            _speed:1.0,
            _step_requested:false,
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
                FixedUpdate,
                advance_simulation_tick
                    .in_set(simulation_tick_set)
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                Update,
                (
                    apply_simulation_controls,
                    process_manual_tick,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn advance_simulation_tick(
    mut _simulation:ResMut<simulation_state>,
){
    _simulation._last_tick=_simulation._clock.advance();
}

fn apply_simulation_controls(
    _simulation:Res<simulation_state>,
    mut _virtual_time:ResMut<Time<Virtual>>,
    mut _applied:Local<Option<(bool,u32)>>,
){
    let _speed=_simulation._speed.clamp(0.1,10.0);
    let _current=(_simulation._paused,_speed.to_bits());

    if *_applied==Some(_current){
        return;
    }

    _virtual_time.set_relative_speed(_speed);

    if _simulation._paused{
        _virtual_time.pause();
    }else{
        _virtual_time.unpause();
    }

    *_applied=Some(_current);
}

fn process_manual_tick(
    mut _simulation:ResMut<simulation_state>,
){
    if !_simulation._step_requested{
        return;
    }

    _simulation._step_requested=false;

    if !_simulation._paused{
        return;
    }

    _simulation._last_tick=_simulation._clock.advance();
}
