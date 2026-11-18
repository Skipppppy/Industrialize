
use bevy::prelude::*;

use crate::console::console_state;
use crate::inventory::ui_mode_state;
use crate::planet_view::planet_res;
use crate::player_controller::{player_observer,player_state};
use crate::simulation::simulation_state;
use crate::AppState;

#[derive(Component)]
struct debug_hud;

pub struct debug_plugin;

impl Plugin for debug_plugin{
    fn build(&self,_app:&mut App){
        _app.add_systems(
            OnEnter(AppState::Planet),
            spawn_debug_hud,
        )
        .add_systems(
            Update,
            (
                toggle_debug,
                update_debug,
            ).chain().run_if(in_state(AppState::Planet)),
        )
        .add_systems(
            Update,
            draw_chunk_debug.run_if(in_state(AppState::Planet)),
        );
    }
}

fn spawn_debug_hud(mut _commands:Commands){
    _commands.spawn((
        Text::new(""),
        TextFont{
            font_size:FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.15,1.0,0.25)),
        Node{
            position_type:PositionType::Absolute,
            top:px(12),
            right:px(12),
            max_width:px(520),
            padding:UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0,0.02,0.0,0.85)),
        Visibility::Hidden,
        debug_hud,
        DespawnOnExit(AppState::Planet),
    ));
}

fn toggle_debug(
    _keys:Res<ButtonInput<KeyCode>>,
    _ui_mode:Res<ui_mode_state>,
    _console:Res<console_state>,
    mut _state:ResMut<player_state>,
    mut _visibility:Single<&mut Visibility,With<debug_hud>>,
){
    if _ui_mode._enabled||_console.open||_console.suppress_player_input{
        return;
    }

    if _keys.just_pressed(KeyCode::F5){
        _state._debug=!_state._debug;

        **_visibility=if _state._debug{
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }
}

fn update_debug(
    _time:Res<Time>,
    _res:Res<planet_res>,
    _state:Res<player_state>,
    _observer:Res<player_observer>,
    _simulation:Res<simulation_state>,
    mut _text:Single<&mut Text,With<debug_hud>>,
    mut _timer:Local<f32>,
    mut _fps:Local<f32>,
){
    if !_state._debug{
        return;
    }

    let _delta=_time.delta_secs().max(0.0001);
    let _instant_fps=1.0/_delta;

    *_fps=if *_fps<=0.0{
        _instant_fps
    }else{
        *_fps*0.85+_instant_fps*0.15
    };

    *_timer+=_delta;

    if *_timer<0.15{
        return;
    }

    *_timer=0.0;

    let _position=if _state._freecam{
        _observer._position
    }else{
        _state._position
    };

    let _up=_position.normalize();

    let _height=_position.length()
        -_res._planet.radius()
        -_res._planet.surface_height_at(_up);

    let _chunks_per_face=_res._planet.chunks_per_face();
    let _total_chunks=6usize
        *(_chunks_per_face as usize)
        .pow(2);

    let (_hour,_minute)=_simulation._clock.time_of_day();
    let _tick=_simulation._clock.tick_index();
    let _day=_simulation._clock.day()+1;

    let _simulation_status=if _simulation._paused{
        "PAUSED"
    }else{
        "RUNNING"
    };

    let _output=format!(
        "DEBUG\nFPS: {:.1}\nFRAME: {:.2} MS\nTICK: {}\nDAY: {}\nCLOCK: {:02}:{:02}\nSIMULATION: {}\nTICK RATE: 60 TPS\nWORLD: {}\nMODE: {}\nPLANET RADIUS: {:.1} M\nPOSITION: {:.2} / {:.2} / {:.2}\nHEIGHT: {:.2} M\nSPEED: {:.2} M/S\nGROUNDED: {}\nGRAVITY: {:.2} M/S2\nCHUNKS: {}/{}\nCHUNK GRID: {} x {}\nCELLS PER FACE: {}\nF4: FREE CAMERA\nF5: HIDE DEBUG",
        *_fps,
        _delta*1000.0,
        _tick,
        _day,
        _hour,
        _minute,
        _simulation_status,
        if _res._generated{"READY"}else{"GENERATING"},
        if _state._freecam{"FREE CAMERA"}else{"PLAYER"},
        _res._planet.radius(),
        _position.x,
        _position.y,
        _position.z,
        _height,
        _state._velocity.length(),
        _state._grounded,
        _res._surface_gravity,
        _res._loaded.len(),
        _total_chunks,
        _chunks_per_face,
        _chunks_per_face,
        _res._planet.cells(),
    );

    if _text.as_str()!=_output{
        _text.0=_output;
    }
}

fn chunk_debug_point(
    _planet:&sim::planet::Planet,
    _face:usize,
    _i:f64,
    _j:f64,
)->Vec3{
    let _direction=_planet.dir_at(_face,_i,_j);
    let _height=_planet.surface_height_at(_direction);
    let _position=_direction*(_planet.radius()+_height+0.15);

    Vec3::new(
        _position.x as f32,
        _position.y as f32,
        _position.z as f32,
    )
}

fn draw_chunk_debug(
    mut _gizmos:Gizmos,
    _res:Res<planet_res>,
    _state:Res<player_state>,
){
    if !_state._debug{
        return;
    }

    let _chunk=_res._planet.chunk_cells() as f64;

    for _key in _res._loaded.keys(){
        let _i0=_key.cx as f64*_chunk;
        let _j0=_key.cy as f64*_chunk;
        let _i1=_i0+_chunk;
        let _j1=_j0+_chunk;
        let _face=_key.face as usize;

        let _edges=[
            ((_i0,_j0),(_i1,_j0)),
            ((_i1,_j0),(_i1,_j1)),
            ((_i1,_j1),(_i0,_j1)),
            ((_i0,_j1),(_i0,_j0)),
        ];

        for ((_start_i,_start_j),(_end_i,_end_j)) in _edges{
            let mut _previous=chunk_debug_point(
                &_res._planet,
                _face,
                _start_i,
                _start_j,
            );

            for _step in 1..=4{
                let _t=_step as f64/4.0;

                let _current=chunk_debug_point(
                    &_res._planet,
                    _face,
                    _start_i+(_end_i-_start_i)*_t,
                    _start_j+(_end_j-_start_j)*_t,
                );

                _gizmos.line(
                    _previous,
                    _current,
                    Color::srgb(0.1,1.0,0.2),
                );

                _previous=_current;
            }
        }
    }
}
