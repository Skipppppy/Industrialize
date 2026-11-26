use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseScrollUnit,MouseWheel};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode,CursorOptions,PrimaryWindow};

use crate::items::{item_registry_resource,item_spawn_queue};
use crate::player_controller::{player_update,teleport_request};
use crate::simulation::simulation_state;
use crate::AppState;

use sim::items::item_id;

#[derive(Resource,Default)]
pub(crate) struct console_state{
    pub(crate) open:bool,
    pub(crate) suppress_player_input:bool,
    _input:String,
    _history:Vec<String>,
    _history_index:Option<usize>,
    _output:Vec<String>,
    _scroll_offset:usize,
    _slide:f32,
    _show_initial_hint:bool,
}

#[derive(Component)]
struct console_panel;

#[derive(Component)]
struct console_display;

#[derive(Component)]
struct console_hint;

#[derive(Component)]
struct console_input;

pub struct console_plugin;

impl Plugin for console_plugin{
    fn build(&self,_app:&mut App){
        _app.init_resource::<console_state>()
            .add_systems(
                OnEnter(AppState::Planet),
                spawn_console,
            )
            .add_systems(
                Update,
                console_update
                    .before(player_update)
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

fn spawn_console(
    mut _commands:Commands,
    mut _state:ResMut<console_state>,
){
    _state.open=false;
    _state.suppress_player_input=false;
    _state._input.clear();
    _state._history.clear();
    _state._history_index=None;
    _state._output.clear();
    _state._scroll_offset=0;
    _state._slide=0.0;
    _state._show_initial_hint=true;

    _commands.spawn((
        Node{
            position_type:PositionType::Absolute,
            left:px(0),
            right:px(0),
            top:percent(-50),
            width:percent(100),
            height:percent(50),
            flex_direction:FlexDirection::Column,
            padding:UiRect::all(px(12)),
            row_gap:px(5),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0,0.0,0.0,0.92)),
        Visibility::Hidden,
        console_panel,
        DespawnOnExit(AppState::Planet),
    )).with_children(|_parent|{
        _parent.spawn((
            Text::new(""),
            TextFont{
                font_size:FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::srgb(0.82,0.85,0.82)),
            Node{
                width:percent(100),
                flex_grow:1.0,
                min_height:px(0),
                ..default()
            },
            console_display,
        ));

        _parent.spawn((
            Text::new(""),
            TextFont{
                font_size:FontSize::Px(12.0),
                ..default()
            },
            TextColor(Color::srgb(0.5,0.5,0.5)),
            Node{
                width:percent(100),
                height:px(18),
                flex_shrink:0.0,
                ..default()
            },
            console_hint,
        ));

        _parent.spawn((
            Text::new("> "),
            TextFont{
                font_size:FontSize::Px(15.0),
                ..default()
            },
            TextColor(Color::srgb(0.9,0.9,0.9)),
            Node{
                width:percent(100),
                height:px(25),
                flex_shrink:0.0,
                ..default()
            },
            console_input,
        ));
    });
}

fn console_update(
    _item_registry:Res<item_registry_resource>,
    mut _item_spawn_queue:ResMut<item_spawn_queue>,
    _time:Res<Time<Real>>,
    _keys:Res<ButtonInput<KeyCode>>,
    mut _keyboard:MessageReader<KeyboardInput>,
    mut _mouse_wheel:MessageReader<MouseWheel>,
    mut _state:ResMut<console_state>,
    mut _teleport:ResMut<teleport_request>,
    mut _simulation:ResMut<simulation_state>,
    mut _panel:Single<(&mut Node,&mut Visibility),With<console_panel>>,
    mut _display:Single<
        &mut Text,
        (With<console_display>,Without<console_input>,Without<console_hint>),
    >,
    mut _hint_text:Single<
        &mut Text,
        (With<console_hint>,Without<console_display>,Without<console_input>),
    >,
    mut _input_text:Single<
        &mut Text,
        (With<console_input>,Without<console_display>,Without<console_hint>),
    >,
    mut _input_color:Single<
        &mut TextColor,
        (With<console_input>,Without<console_display>,Without<console_hint>),
    >,
    _window:Single<&Window,With<PrimaryWindow>>,
    mut _cursor:Single<&mut CursorOptions,With<PrimaryWindow>>,
){
    _state.suppress_player_input=false;

    if _keys.just_pressed(KeyCode::ShiftRight){
        _state.open=!_state.open;
        _state.suppress_player_input=true;
    }

    if _state.open&&_keys.just_pressed(KeyCode::Escape){
        _state.open=false;
        _state.suppress_player_input=true;
    }

    if _state.open{
        _state.suppress_player_input=true;
    }

    _cursor.visible=_state.open;
    _cursor.grab_mode=if _state.open{
        CursorGrabMode::None
    }else{
        CursorGrabMode::Locked
    };

    let _target=if _state.open{1.0}else{0.0};
    let _step=_time.delta_secs()*5.0;

    _state._slide+=(
        _target-_state._slide
    ).clamp(-_step,_step);

    _state._slide=_state._slide.clamp(0.0,1.0);

    _panel.0.top=percent(-50.0*(1.0-_state._slide));

    *_panel.1=if _state.open||_state._slide>0.001{
        Visibility::Visible
    }else{
        Visibility::Hidden
    };

    for _wheel in _mouse_wheel.read(){
        if !_state.open{
            continue;
        }

        let _amount=match _wheel.unit{
            MouseScrollUnit::Line=>{
                (_wheel.y.abs()*3.0).ceil() as usize
            }
            MouseScrollUnit::Pixel=>{
                (_wheel.y.abs()/18.0).ceil() as usize
            }
        };

        if _wheel.y>0.0{
            _state._scroll_offset=
                _state._scroll_offset.saturating_add(_amount);
        }else if _wheel.y<0.0{
            _state._scroll_offset=
                _state._scroll_offset.saturating_sub(_amount);
        }
    }

    for _event in _keyboard.read(){
        if !_state.open||_event.state!=ButtonState::Pressed{
            continue;
        }

        match _event.key_code{
            KeyCode::Backspace=>{
                _state._input.pop();
            }
            KeyCode::Enter|KeyCode::NumpadEnter=>{
                let _command=std::mem::take(&mut _state._input);

                _state._history_index=None;

                execute_command(
                    &_item_registry,
                    &mut _item_spawn_queue,
                    &_command,
                    &mut _state,
                    &mut _teleport,
                    &mut _simulation,
                );

                _state._scroll_offset=0;
                _state._show_initial_hint=false;
            }
            KeyCode::ArrowUp=>{
                history_up(&mut _state);
            }
            KeyCode::ArrowDown=>{
                history_down(&mut _state);
            }
            _=>{
                if let Some(_typed)=_event.text.as_deref(){
                    if !_typed.is_empty(){
                        _state._show_initial_hint=false;
                    }

                    for _character in _typed.chars(){
                        if !_character.is_control()
                            &&_state._input.chars().count()<160
                        {
                            _state._input.push(_character);
                        }
                    }
                }
            }
        }
    }

    let _visible_lines=(
        (_window.height()*0.5-75.0)/18.0
    ).max(1.0) as usize;

    let _max_scroll=_state._output.len()
        .saturating_sub(_visible_lines);

    _state._scroll_offset=
        _state._scroll_offset.min(_max_scroll);

    let _end=_state._output.len()
        .saturating_sub(_state._scroll_offset);

    let _start=_end.saturating_sub(_visible_lines);

    let _history_text=_state._output[_start.._end]
        .iter()
        .map(|_line|{
            _line.chars().take(140).collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    _display.0=_history_text;

    _hint_text.0=argument_hint(&_state._input).to_string();

    if _state._show_initial_hint&&_state._input.is_empty(){
        _input_text.0="> Type 'HELP' to see available commands.".to_string();
        _input_color.0=Color::srgb(0.5,0.5,0.5);
    }else{
        _input_text.0=format!("> {}_",_state._input);
        _input_color.0=Color::srgb(0.9,0.9,0.9);
    }
}

fn argument_hint(_input:&str)->&'static str{
    let _parts=_input.split_whitespace().collect::<Vec<_>>();

    let Some(_name)=_parts.first()else{
        return "";
    };

    if _name.eq_ignore_ascii_case("tp"){
        return match _parts.len(){
            1=>"x y z — world coordinates in meters",
            2=>"y z — enter the remaining coordinates",
            3=>"z — enter the final coordinate",
            _=>"",
        };
    }

    if _name.eq_ignore_ascii_case("echo")&&_parts.len()==1{
        return "text — enter the text to display";
    }

    if _name.eq_ignore_ascii_case("spawn"){
        return match _parts.len(){
            1=>"item <parent_id> <sub_id> [quantity|-] [durability|-]",
            2=>"parent_id sub_id [quantity|-] [durability|-]",
            3=>"sub_id [quantity|-] [durability|-]",
            4=>"quantity or - to skip quantity; optional durability",
            5=>"durability value or - to skip",
            _=>"",
        };
    }

    if _name.eq_ignore_ascii_case("tick"){
        return match _parts.len(){
            1=>"pause, resume, step or set <absolute_tick>",
            2 if _parts[1].eq_ignore_ascii_case("set")=>{
                "absolute tick number"
            }
            _=>"",
        };
    }

    if _name.eq_ignore_ascii_case("time"){
        return match _parts.len(){
            1=>"SPEED <multiplier> or dawn, morning, day, evening, sunset, night, midnight, predawn or HH:MM",
            2 if _parts[1].eq_ignore_ascii_case("speed")=>"multiplier from 0.05 to 100; 1 = normal speed",
            _=>"",
        };
    }

    ""
}

fn push_line(
    _state:&mut console_state,
    _line:String,
){
    _state._output.push(_line);

    if _state._output.len()>100{
        _state._output.remove(0);
    }
}

fn execute_command(
    _item_registry:&item_registry_resource,
    _item_spawn_queue:&mut item_spawn_queue,
    _raw:&str,
    _state:&mut console_state,
    _teleport:&mut teleport_request,
    _simulation:&mut simulation_state,
){
    let _command=_raw.trim();

    if _command.is_empty(){
        return;
    }

    _state._history.push(_command.to_string());

    if _state._history.len()>64{
        _state._history.remove(0);
    }

    push_line(_state,format!("> {}",_command));

    let mut _split=_command.splitn(2,char::is_whitespace);
    let _name=_split.next().unwrap_or("");
    let _args=_split.next().unwrap_or("").trim();

    if _name.eq_ignore_ascii_case("help"){
        push_line(_state,"HELP - show available commands".to_string());
        push_line(_state,"ECHO <text> - display text".to_string());
        push_line(_state,"CLS - clear console".to_string());
        push_line(_state,"TP <x> <y> <z> - teleport to coordinates".to_string());
        push_line(_state,"SPAWN ITEM <parent_id> <sub_id> [quantity|-] [durability|-]".to_string());
        push_line(_state,"TICK - show current simulation tick".to_string());
        push_line(_state,"TICK PAUSE - pause simulation".to_string());
        push_line(_state,"TICK RESUME - resume simulation".to_string());
        push_line(_state,"TICK STEP - advance exactly one tick".to_string());
        push_line(_state,"TICK SET <absolute_tick> - set simulation tick".to_string());
        push_line(_state,"TIME <word|HH:MM> - set time of day".to_string());
        push_line(_state,"TIME SPEED <multiplier> - set global simulation speed (0.05-100)".to_string());
        return;
    }

    if _name.eq_ignore_ascii_case("echo"){
        push_line(_state,_args.to_string());
        return;
    }

    if _name.eq_ignore_ascii_case("spawn"){
        command_spawn_item(
            _args,
            _state,
            _item_registry,
            _item_spawn_queue,
        );
        return;
    }

    if _name.eq_ignore_ascii_case("tick"){
        command_tick(
            _args,
            _state,
            _simulation,
        );
        return;
    }

    if _name.eq_ignore_ascii_case("time"){
        command_time(
            _args,
            _state,
            _simulation,
        );
        return;
    }

    if _name.eq_ignore_ascii_case("cls"){
        _state._output.clear();
        _state._scroll_offset=0;
        return;
    }

    if _name.eq_ignore_ascii_case("tp"){
        let _coordinates=_args.split_whitespace().collect::<Vec<_>>();

        if _coordinates.len()!=3{
            push_line(
                _state,
                "Usage: TP <x> <y> <z>".to_string(),
            );
            return;
        }

        let _x=_coordinates[0].parse::<f64>();
        let _y=_coordinates[1].parse::<f64>();
        let _z=_coordinates[2].parse::<f64>();

        match (_x,_y,_z){
            (Ok(_x),Ok(_y),Ok(_z))
                if _x.is_finite()&&_y.is_finite()&&_z.is_finite()=>
            {
                _teleport.position=Some(sim::glam::DVec3::new(
                    _x,
                    _y,
                    _z,
                ));

                push_line(
                    _state,
                    "Teleport requested.".to_string(),
                );
            }
            _=>{
                push_line(
                    _state,
                    "Invalid coordinates. Use: TP <x> <y> <z>".to_string(),
                );
            }
        }

        return;
    }

    push_line(
        _state,
        format!("Unknown command: {}",_name),
    );
}

fn command_time(
    _args:&str,
    _state:&mut console_state,
    _simulation:&mut simulation_state,
){
    let _parts=_args.split_whitespace().collect::<Vec<_>>();

    if _parts.first().is_some_and(|_part|_part.eq_ignore_ascii_case("speed")){
        if _parts.len()==1{
            push_line(
                _state,
                format!("SIMULATION SPEED: {:.2}x",_simulation._speed),
            );
            push_line(
                _state,
                "Usage: TIME SPEED <multiplier> (0.05-100; 1 = normal speed)".to_string(),
            );
            return;
        }

        if _parts.len()!=2{
            push_line(
                _state,
                "Usage: TIME SPEED <multiplier> (0.05-100; 1 = normal speed)".to_string(),
            );
            return;
        }

        let _speed=match _parts[1].parse::<f64>(){
            Ok(_speed) if _speed.is_finite()&&(0.05..=100.0).contains(&_speed)=>_speed,
            _=>{
                push_line(
                    _state,
                    "Invalid speed. Use a value from 0.05 to 100.".to_string(),
                );
                return;
            }
        };

        _simulation._requested_speed=Some(_speed);

        push_line(
            _state,
            format!("Simulation speed change queued: {:.2}x.",_speed),
        );
        return;
    }

    if _args.is_empty(){
        let (_hour,_minute)=_simulation._clock.time_of_day();

        push_line(
            _state,
            format!("CLOCK: {:02}:{:02}",_hour,_minute),
        );
        push_line(
            _state,
            format!("SIMULATION SPEED: {:.2}x",_simulation._speed),
        );
        push_line(
            _state,
            "Usage: TIME <word|HH:MM> or TIME SPEED <multiplier>".to_string(),
        );
        return;
    }

    let Some((_hour,_minute))=_simulation._clock.preset_time(_args)else{
        push_line(
            _state,
            "Unknown time. Use: dawn, morning, day, evening, sunset, night, midnight, predawn or HH:MM. Use TIME SPEED <multiplier> to change simulation speed.".to_string(),
        );
        return;
    };

    _simulation._last_tick=_simulation._clock.set_time_of_day(
        _hour,
        _minute,
    );
    _simulation._tick_advanced=false;
    _simulation._step_requested=false;

    push_line(
        _state,
        format!(
            "Time set to {:02}:{:02} (tick {}).",
            _hour,
            _minute,
            _simulation._clock.tick_index(),
        ),
    );
}

fn command_tick(
    _args:&str,
    _state:&mut console_state,
    _simulation:&mut simulation_state,
){
    let _parts=_args.split_whitespace().collect::<Vec<_>>();

    if _parts.is_empty(){
        let (_hour,_minute)=_simulation._clock.time_of_day();

        push_line(
            _state,
            format!("TICK: {}",_simulation._clock.tick_index()),
        );
        push_line(
            _state,
            format!("DAY: {}",_simulation._clock.day()+1),
        );
        push_line(
            _state,
            format!("CLOCK: {:02}:{:02}",_hour,_minute),
        );
        push_line(
            _state,
            format!(
                "STATE: {}",
                if _simulation._paused{"PAUSED"}else{"RUNNING"},
            ),
        );
        push_line(
            _state,
            "TICK RATE: 60 TPS".to_string(),
        );
        push_line(
            _state,
            format!("SIMULATION SPEED: {:.2}x",_simulation._speed),
        );
        return;
    }

    if _parts[0].eq_ignore_ascii_case("pause"){
        _simulation._paused=true;
        _simulation._step_requested=false;

        push_line(
            _state,
            "Simulation paused.".to_string(),
        );
        return;
    }

    if _parts[0].eq_ignore_ascii_case("resume"){
        _simulation._paused=false;
        _simulation._step_requested=false;

        push_line(
            _state,
            "Simulation resumed.".to_string(),
        );
        return;
    }

    if _parts[0].eq_ignore_ascii_case("step"){
        if !_simulation._paused{
            push_line(
                _state,
                "Pause simulation before stepping.".to_string(),
            );
            return;
        }

        if _simulation._step_requested{
            push_line(
                _state,
                "A tick is already queued.".to_string(),
            );
            return;
        }

        _simulation._step_requested=true;

        push_line(
            _state,
            "One tick queued.".to_string(),
        );
        return;
    }

    if _parts[0].eq_ignore_ascii_case("set"){
        if !_simulation._paused{
            push_line(
                _state,
                "Pause simulation before setting the tick.".to_string(),
            );
            return;
        }

        let Some(_value)=_parts.get(1)else{
            push_line(
                _state,
                "Usage: TICK SET <absolute_tick>".to_string(),
            );
            return;
        };

        let _tick=match _value.parse::<u64>(){
            Ok(_tick)=>_tick,
            Err(_)=>{
                push_line(
                    _state,
                    "Invalid tick value.".to_string(),
                );
                return;
            }
        };

        _simulation._last_tick=_simulation._clock.set_tick(_tick);
        _simulation._tick_advanced=false;
        _simulation._step_requested=false;

        push_line(
            _state,
            format!("Tick set to {}.",_tick),
        );
        return;
    }

    push_line(
        _state,
        "Usage: TICK [PAUSE|RESUME|STEP|SET <absolute_tick>]".to_string(),
    );
}

fn command_spawn_item(
    _args:&str,
    _state:&mut console_state,
    _registry:&item_registry_resource,
    _queue:&mut item_spawn_queue,
){
    let _parts=_args.split_whitespace().collect::<Vec<_>>();

    if _parts.len()<3
        ||_parts.len()>5
        ||!_parts[0].eq_ignore_ascii_case("item")
    {
        push_line(
            _state,
            "Usage: SPAWN ITEM <parent_id> <sub_id> [quantity|-] [durability|-]".to_string(),
        );
        return;
    }

    let _parent=match _parts[1].parse::<u16>(){
        Ok(_value)=>_value,
        Err(_)=>{
            push_line(_state,"Invalid parent ID.".to_string());
            return;
        }
    };

    let _sub=match _parts[2].parse::<u32>(){
        Ok(_value)=>_value,
        Err(_)=>{
            push_line(_state,"Invalid sub ID.".to_string());
            return;
        }
    };

    let _quantity=match _parts.get(3){
        Some(&_value) if _value!="-"=>match _value.parse::<u32>(){
            Ok(_value)=>Some(_value),
            Err(_)=>{
                push_line(_state,"Invalid quantity.".to_string());
                return;
            }
        },
        _=>None,
    };

    let _durability=match _parts.get(4){
        Some(&_value) if _value!="-"=>match _value.parse::<f32>(){
            Ok(_value) if _value.is_finite()=>Some(_value),
            _=>{
                push_line(_state,"Invalid durability.".to_string());
                return;
            }
        },
        _=>None,
    };

    let _id=item_id::new(_parent,_sub);

    let _definition=match _registry.0.get(_id){
        Some(_definition)=>_definition,
        None=>{
            push_line(
                _state,
                format!("Unknown item ID: {}:{}",_parent,_sub),
            );
            return;
        }
    };

    let _name=_definition._name.clone();

    if _definition._model.is_none(){
        push_line(
            _state,
            format!("Item {}:{} has no 3D model assigned.",_parent,_sub),
        );
        return;
    }

    let _instance=match _registry.0.create_instance(
        _id,
        _quantity,
        _durability,
    ){
        Ok(_instance)=>_instance,
        Err(_error)=>{
            push_line(_state,_error);
            return;
        }
    };

    let _quantity_text=_instance._quantity
        .map(|_value|format!(" | quantity: {}",_value))
        .unwrap_or_default();

    let _durability_text=_instance._durability
        .map(|_value|format!(" | durability: {}",_value))
        .unwrap_or_default();

    _queue.0.push_back(_instance);

    push_line(
        _state,
        format!(
            "Spawn queued: {} [{}:{}]{}{}",
            _name,
            _parent,
            _sub,
            _quantity_text,
            _durability_text,
        ),
    );
}

fn history_up(_state:&mut console_state){
    if _state._history.is_empty(){
        return;
    }

    let _index=match _state._history_index{
        Some(_index)=>_index.saturating_sub(1),
        None=>_state._history.len()-1,
    };

    _state._history_index=Some(_index);
    _state._input=_state._history[_index].clone();
    _state._show_initial_hint=false;
}

fn history_down(_state:&mut console_state){
    let Some(_index)=_state._history_index else{
        return;
    };

    if _index+1<_state._history.len(){
        let _next=_index+1;
        _state._history_index=Some(_next);
        _state._input=_state._history[_next].clone();
    }else{
        _state._history_index=None;
        _state._input.clear();
    }

    _state._show_initial_hint=false;
}