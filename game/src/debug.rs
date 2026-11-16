
use bevy::prelude::*;
use crate::planet_view::planet_res;
use crate::console::console_state;
use crate::inventory::ui_mode_state;
use crate::player_controller::{player_observer,player_state};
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
        TextColor(Color::WHITE),
        Node{
            position_type:PositionType::Absolute,
            top:px(12),
            right:px(12),
            max_width:px(520),
            padding:UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0,0.0,0.0,0.75)),
        Visibility::Hidden,
        debug_hud,
        DespawnOnExit(AppState::Planet),
    ));
}

fn toggle_debug(
    _keys:Res<ButtonInput<KeyCode>>,
    _console:Res<console_state>,
    _ui_mode:Res<ui_mode_state>,
    mut _state:ResMut<player_state>,
    mut _visibility:Single<&mut Visibility,With<debug_hud>>,
){
    if _console.open||_console.suppress_player_input||_ui_mode._enabled{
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

    let _output=format!(
        "PLAYER DEBUG\nFPS: {:.1}\nFRAME: {:.2} MS\nWORLD: {}\nMODE: {}\nPLANET RADIUS: {:.1} M\nPOSITION: {:.2} / {:.2} / {:.2}\nHEIGHT: {:.2} M\nSPEED: {:.2} M/S\nGROUNDED: {}\nGRAVITY: {:.2} M/S2\nLOADED CHUNKS: {}\nF4: FREE CAMERA\nF5: HIDE DEBUG",
        *_fps,
        _delta*1000.0,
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
    );

    if _text.as_str()!=_output{
        _text.0=_output;
    }
}
