use bevy::asset::RenderAssetUsages;
use bevy::light::{GlobalAmbientLight,NotShadowCaster,NotShadowReceiver,Skybox};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d,
    TextureDimension,
    TextureFormat,
    TextureViewDescriptor,
    TextureViewDimension,
};

use crate::planet_view::{
    moon_light,
    moon_visual,
    planet_light,
    sun_visual,
};
use crate::simulation::simulation_state;
use crate::AppState;

const _sun_illuminance:f32=10000.0;
const _moon_illuminance:f32=700.0;
const _skybox_day_brightness:f32=2500.0;
const _skybox_night_brightness:f32=30.0;
const _skybox_size:u32=64;
const _ambient_day_brightness:f32=130.0;
const _ambient_night_brightness:f32=8.0;
const _ambient_moon_boost:f32=10.0;
const _ambient_twilight_boost:f32=120.0;
const _twilight_light_lift:f32=0.45;
const _sun_distance:f32=900.0;
const _sun_angular_radius:f32=0.02;
const _moon_distance:f32=880.0;
const _moon_angular_radius:f32=0.012;
const _star_distance:f32=1500.0;
const _star_count:u32=3000;

#[derive(Resource)]
pub(crate) struct sky_settings{
    pub(crate) _enabled:bool,
    pub(crate) _planet_center:Vec3,
}

impl Default for sky_settings{
    fn default()->Self{
        Self{
            _enabled:true,
            _planet_center:Vec3::ZERO,
        }
    }
}

impl sky_settings{
    pub(crate) fn set_enabled(&mut self,_enabled:bool){
        self._enabled=_enabled;
    }

    pub(crate) fn set_center(&mut self,_center:Vec3){
        self._planet_center=_center;
    }
}

#[derive(Resource,Default)]
struct skybox_state{
    _image:Option<Handle<Image>>,
}

#[derive(Component)]
struct star_visual;

pub(crate) struct sky_plugin;

impl Plugin for sky_plugin{
    fn build(&self,_app:&mut App){
        _app.insert_resource(GlobalAmbientLight{
            color:Color::srgb(0.12,0.15,0.21),
            brightness:_ambient_day_brightness,
            ..default()
        })
            .init_resource::<sky_settings>()
            .init_resource::<skybox_state>()
            .add_systems(
                OnEnter(AppState::Planet),
                (
                    spawn_skybox,
                    spawn_stars,
                ),
            )
            .add_systems(
                Update,
                (
                    update_planet_lighting,
                    update_moon_light,
                    update_sun_visual,
                    update_moon_visual,
                    update_stars,
                    update_space_skybox,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn smooth_step(_edge0:f32,_edge1:f32,_value:f32)->f32{
    let _t=((_value-_edge0)/(_edge1-_edge0))
        .clamp(0.0,1.0);

    _t*_t*(3.0-2.0*_t)
}

fn hash(mut _value:u32)->u32{
    _value^=_value>>16;
    _value=_value.wrapping_mul(0x7feb352d);
    _value^=_value>>15;
    _value=_value.wrapping_mul(0x846ca68b);
    _value^=_value>>16;
    _value
}

fn cube_direction(
    _face:u32,
    _x:u32,
    _y:u32,
    _size:u32,
)->Vec3{
    let _u=((_x as f32+0.5)/_size as f32)*2.0-1.0;
    let _v=((_y as f32+0.5)/_size as f32)*2.0-1.0;

    match _face{
        0=>Vec3::new(1.0,-_v,-_u),
        1=>Vec3::new(-1.0,-_v,_u),
        2=>Vec3::new(_u,1.0,_v),
        3=>Vec3::new(_u,-1.0,-_v),
        4=>Vec3::new(_u,-_v,1.0),
        _=>Vec3::new(-_u,-_v,-1.0),
    }.normalize()
}

fn cube_directions()->&'static Vec<Vec3>{
    static _cache:std::sync::OnceLock<Vec<Vec3>>=std::sync::OnceLock::new();

    _cache.get_or_init(||{
        let mut _list=Vec::with_capacity(
            (_skybox_size*_skybox_size*6) as usize
        );

        for _face in 0..6u32{
            for _y in 0.._skybox_size{
                for _x in 0.._skybox_size{
                    _list.push(cube_direction(
                        _face,
                        _x,
                        _y,
                        _skybox_size,
                    ));
                }
            }
        }

        _list
    })
}

fn interpolated_sun_direction(
    _simulation:&simulation_state,
    _fixed_time:&Time<Fixed>,
)->Vec3{
    let _clock=&_simulation._clock;

    let _overstep=if _simulation._paused{
        0.0
    }else{
        _fixed_time.overstep_fraction_f64()
    };

    let _cycle_ticks=_clock.cycle_ticks().max(1) as f64;

    let _phase=(
        _clock.cycle_tick() as f64+_overstep
    )/_cycle_ticks;

    let _angle=_phase*std::f64::consts::TAU;

    Vec3::new(
        _angle.cos() as f32,
        _angle.sin() as f32,
        0.0,
    ).normalize_or_zero()
}

fn create_skybox(
    _up:Vec3,
    _sun_direction:Vec3,
)->Image{
    let _size=_skybox_size;
    let mut _data=vec![0u8;(_size*_size*6*4) as usize];
    let _directions=cube_directions();

    let _up=_up.normalize_or_zero();
    let _sun_direction=_sun_direction.normalize_or_zero();

    let _sun_elevation=_up.dot(_sun_direction);

    let _day=smooth_step(
        -0.25,
        0.30,
        _sun_elevation,
    );

    let _twilight=1.0-smooth_step(
        0.0,
        0.50,
        _sun_elevation.abs(),
    );

    let _sun_horizontal=(
        _sun_direction-_up*_sun_elevation
    ).normalize_or_zero();

    let _day_zenith=Vec3::new(
        0.20,
        0.39,
        0.68,
    );

    let _day_horizon=Vec3::new(
        0.48,
        0.61,
        0.73,
    );

    let _night_zenith=Vec3::new(
        0.002,
        0.004,
        0.012,
    );

    let _night_horizon=Vec3::new(
        0.012,
        0.019,
        0.042,
    );

    let _orange=Vec3::new(
        0.95,
        0.34,
        0.12,
    );

    for _face in 0..6u32{
        for _y in 0.._size{
            for _x in 0.._size{
                let _index=(_face*_size*_size+_y*_size+_x) as usize;
                let _direction=_directions[_index];

                let _height=_direction.dot(_up);

                let _vertical=smooth_step(
                    0.0,
                    0.85,
                    _height.clamp(0.0,1.0),
                );

                let _day_color=_day_horizon.lerp(
                    _day_zenith,
                    _vertical.powf(0.65),
                );

                let _night_color=_night_horizon.lerp(
                    _night_zenith,
                    _vertical.powf(0.65),
                );

                let mut _color=_night_color.lerp(
                    _day_color,
                    _day,
                );

                let _horizontal=(
                    _direction-_up*_height
                ).normalize_or_zero();

                let _sun_alignment=_horizontal
                    .dot(_sun_horizontal)
                    .max(0.0);

                let _above_mask=1.0-smooth_step(
                    0.0,
                    0.55,
                    _height.max(0.0),
                );

                let _below_mask=smooth_step(
                    -0.75,
                    0.0,
                    _height,
                );

                let _horizon_mask=_above_mask*_below_mask;

                let _glow=_sun_alignment.powf(8.0)
                    *_horizon_mask
                    *_twilight;

                let _wide_glow=_sun_alignment.powf(3.0)
                    *_horizon_mask
                    *_twilight
                    *0.28;

                _color=_color.lerp(
                    _orange,
                    (_glow*0.9+_wide_glow).clamp(0.0,1.0),
                );

                let _color=_color.clamp(
                    Vec3::ZERO,
                    Vec3::ONE,
                );

                let _offset=_index*4;

                for _channel in 0..3usize{
                    let _value=match _channel{
                        0=>_color.x,
                        1=>_color.y,
                        _=>_color.z,
                    };

                    let _noise=(
                        hash((_offset+_channel) as u32)%1024
                    ) as f32/1024.0-0.5;

                    _data[_offset+_channel]=(
                        _value*255.0+_noise
                    ).round().clamp(0.0,255.0) as u8;
                }

                _data[_offset+3]=255;
            }
        }
    }

    let mut _image=Image::new(
        Extent3d{
            width:_size,
            height:_size,
            depth_or_array_layers:6,
        },
        TextureDimension::D2,
        _data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD|RenderAssetUsages::RENDER_WORLD,
    );

    _image.texture_view_descriptor=Some(
        TextureViewDescriptor{
            dimension:Some(TextureViewDimension::Cube),
            ..default()
        }
    );

    _image
}

fn spawn_skybox(
    mut _images:ResMut<Assets<Image>>,
    mut _state:ResMut<skybox_state>,
){
    _state._image=Some(_images.add(
        create_skybox(
            Vec3::Y,
            Vec3::X,
        )
    ));
}

fn spawn_stars(
    mut _commands:Commands,
    mut _meshes:ResMut<Assets<Mesh>>,
    mut _materials:ResMut<Assets<StandardMaterial>>,
){
    let mut _positions=Vec::with_capacity(_star_count as usize);
    let mut _normals=Vec::with_capacity(_star_count as usize);
    let mut _colors=Vec::with_capacity(_star_count as usize);

    for _index in 0.._star_count{
        let _a=hash(_index.wrapping_mul(3).wrapping_add(11));
        let _b=hash(_index.wrapping_mul(5).wrapping_add(23));
        let _c=hash(_index.wrapping_mul(7).wrapping_add(37));

        let _z=(_a as f32/u32::MAX as f32)*2.0-1.0;
        let _phi=(_b as f32/u32::MAX as f32)*std::f32::consts::TAU;
        let _ring=(1.0-_z*_z).max(0.0).sqrt();

        let _direction=Vec3::new(
            _ring*_phi.cos(),
            _z,
            _ring*_phi.sin(),
        );

        let _warmth=(_c%100) as f32/100.0;
        let _level=0.85+0.15*((_c>>8)%100) as f32/100.0;

        _positions.push((_direction*_star_distance).to_array());
        _normals.push((-_direction).to_array());

        _colors.push([
            _level,
            _level*(0.92+0.08*(1.0-_warmth)),
            _level*(0.85+0.15*(1.0-_warmth)),
            1.0,
        ]);
    }

    let mut _mesh=Mesh::new(
        PrimitiveTopology::PointList,
        RenderAssetUsages::MAIN_WORLD|RenderAssetUsages::RENDER_WORLD,
    );

    _mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION,_positions);
    _mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL,_normals);
    _mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR,_colors);

    let _material=_materials.add(StandardMaterial{
        base_color:Color::srgba(1.0,1.0,1.0,1.0),
        unlit:true,
        fog_enabled:false,
        alpha_mode:AlphaMode::Blend,
        ..default()
    });

    _commands.spawn((
        Mesh3d(_meshes.add(_mesh)),
        MeshMaterial3d(_material),
        Transform::default(),
        Visibility::Hidden,
        star_visual,
        NotShadowCaster,
        NotShadowReceiver,
        DespawnOnExit(AppState::Planet),
    ));
}

fn update_planet_lighting(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _ambient:ResMut<GlobalAmbientLight>,
    mut _lights:Query<
        (
            &mut DirectionalLight,
            &mut Transform,
        ),
        (
            With<planet_light>,
            Without<Camera3d>,
            Without<sun_visual>,
            Without<moon_light>,
            Without<moon_visual>,
        ),
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    if _sun_direction==Vec3::ZERO{
        return;
    }

    let _up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    if _up==Vec3::ZERO{
        return;
    }

    let _elevation=_up.dot(_sun_direction);
    let _daylight=smooth_step(-0.25,0.30,_elevation);
    let _sun_strength=smooth_step(-0.10,0.25,_elevation);
    let _moon_strength=smooth_step(0.0,0.20,-_elevation);

    let _twilight=smooth_step(-0.18,0.0,_elevation)
        *(1.0-smooth_step(0.0,0.45,_elevation));

    _ambient.brightness=_ambient_night_brightness
        +(
            _ambient_day_brightness-_ambient_night_brightness
        )*_daylight
        +_ambient_moon_boost*_moon_strength
        +_ambient_twilight_boost*_twilight;

    _ambient.color=Color::srgb(
        0.12+0.60*_twilight,
        0.15+0.28*_twilight,
        0.21+0.05*_twilight,
    );

    let _light_direction=(
        _sun_direction+_up*_twilight_light_lift*_twilight
    ).normalize_or_zero();

    if _light_direction==Vec3::ZERO{
        return;
    }

    let _light_elevation=_up.dot(_light_direction);
    let _warmth=smooth_step(0.0,0.35,_elevation);

    let _look_up=if _light_direction.dot(Vec3::Y).abs()>0.98{
        Vec3::Z
    }else{
        Vec3::Y
    };

    for (mut _light,mut _transform) in &mut _lights{
        _light.illuminance=_sun_illuminance*_sun_strength;
        _light.color=Color::srgb(
            1.0,
            0.62+0.38*_warmth,
            0.38+0.62*_warmth,
        );
        _light.shadow_maps_enabled=_light_elevation>0.05;
        _light.shadow_depth_bias=0.03;
        _light.shadow_normal_bias=1.2;

        *_transform=Transform::IDENTITY.looking_to(
            -_light_direction,
            _look_up,
        );
    }
}

fn update_moon_light(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _lights:Query<
        (
            &mut DirectionalLight,
            &mut Transform,
        ),
        (
            With<moon_light>,
            Without<Camera3d>,
            Without<sun_visual>,
            Without<planet_light>,
            Without<moon_visual>,
        ),
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    if _sun_direction==Vec3::ZERO{
        return;
    }

    let _moon_direction=-_sun_direction;

    let _up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    if _up==Vec3::ZERO{
        return;
    }

    let _moon_elevation=_up.dot(_moon_direction);
    let _moon_strength=smooth_step(0.0,0.20,_moon_elevation);

    let _look_up=if _moon_direction.dot(Vec3::Y).abs()>0.98{
        Vec3::Z
    }else{
        Vec3::Y
    };

    for (mut _light,mut _transform) in &mut _lights{
        _light.illuminance=_moon_illuminance*_moon_strength;
        _light.shadow_maps_enabled=_moon_elevation>0.03;
        _light.shadow_depth_bias=0.03;
        _light.shadow_normal_bias=1.2;

        *_transform=Transform::IDENTITY.looking_to(
            -_moon_direction,
            _look_up,
        );
    }
}

fn update_sun_visual(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _suns:Query<
        (&mut Transform,&mut Visibility),
        (
            With<sun_visual>,
            Without<planet_light>,
            Without<moon_light>,
            Without<moon_visual>,
            Without<Camera3d>,
        ),
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    if _sun_direction==Vec3::ZERO{
        return;
    }

    let _camera_up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    let _elevation=_camera_up.dot(_sun_direction);

    let _sun_fade=smooth_step(
        -0.035,
        0.015,
        _elevation,
    );

    for (mut _transform,mut _visibility) in &mut _suns{
        _transform.translation=
            _camera.translation+_sun_direction*_sun_distance;

        _transform.scale=Vec3::splat(
            _sun_distance*_sun_angular_radius*_sun_fade,
        );

        *_visibility=if _settings._enabled&&_sun_fade>0.001{
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }
}

fn update_moon_visual(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _moons:Query<
        (&mut Transform,&mut Visibility),
        (
            With<moon_visual>,
            Without<planet_light>,
            Without<moon_light>,
            Without<sun_visual>,
            Without<Camera3d>,
        ),
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    if _sun_direction==Vec3::ZERO{
        return;
    }

    let _moon_direction=-_sun_direction;

    let _camera_up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    let _elevation=_camera_up.dot(_moon_direction);

    let _moon_fade=smooth_step(
        -0.035,
        0.015,
        _elevation,
    );

    for (mut _transform,mut _visibility) in &mut _moons{
        _transform.translation=
            _camera.translation+_moon_direction*_moon_distance;

        _transform.scale=Vec3::splat(
            _moon_distance*_moon_angular_radius*_moon_fade,
        );

        *_visibility=if _settings._enabled&&_moon_fade>0.001{
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }
}

fn update_stars(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _materials:ResMut<Assets<StandardMaterial>>,
    mut _stars:Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        (
            With<star_visual>,
            Without<Camera3d>,
        ),
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    let _up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    let _elevation=_up.dot(_sun_direction);

    let _visibility_amount=1.0-smooth_step(-0.25,0.05,_elevation);

    for (mut _transform,mut _visibility,_material) in &mut _stars{
        _transform.translation=_camera.translation;

        if let Some(mut _asset)=_materials.get_mut(&_material.0){
            _asset.base_color=Color::srgba(
                1.0,
                1.0,
                1.0,
                _visibility_amount,
            );
        }

        *_visibility=if _settings._enabled&&_visibility_amount>0.01{
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }
}

fn update_space_skybox(
    mut _commands:Commands,
    mut _images:ResMut<Assets<Image>>,
    _state:Res<skybox_state>,
    _settings:Res<sky_settings>,
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _cameras:Query<
        (
            Entity,
            Option<&mut Skybox>,
        ),
        With<Camera3d>,
    >,
){
    let Some(_handle)=_state._image.clone()else{
        return;
    };

    if !_settings._enabled{
        for (_entity,_skybox) in &mut _cameras{
            if _skybox.is_some(){
                _commands.entity(_entity).remove::<Skybox>();
            }
        }

        return;
    }

    let _up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    let _up=if _up==Vec3::ZERO{
        Vec3::Y
    }else{
        _up
    };

    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    let _daylight=smooth_step(
        -0.25,
        0.30,
        _up.dot(_sun_direction),
    );

    let _brightness=_skybox_night_brightness
        +(
            _skybox_day_brightness-_skybox_night_brightness
        )*_daylight;

    if let Some(mut _image)=_images.get_mut(&_handle){
        *_image=create_skybox(
            _up,
            _sun_direction,
        );
    }

    for (_entity,_skybox) in &mut _cameras{
        match _skybox{
            Some(mut _skybox)=>{
                _skybox.image=Some(_handle.clone());
                _skybox.brightness=_brightness;
            }
            None=>{
                _commands.entity(_skybox_entity_fix(_entity)).insert(Skybox{
                    image:Some(_handle.clone()),
                    brightness:_brightness,
                    ..default()
                });
            }
        }
    }
}

fn _skybox_entity_fix(_entity:Entity)->Entity{
    _entity
}