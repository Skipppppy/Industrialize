
use bevy::asset::RenderAssetUsages;
use bevy::light::{GlobalAmbientLight,Skybox};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d,
    TextureDimension,
    TextureFormat,
    TextureViewDescriptor,
    TextureViewDimension,
};
use crate::planet_view::planet_light;
use crate::simulation::simulation_state;
use crate::AppState;

const _skybox_brightness:f32=120.0;
const _sun_illuminance:f32=2600.0;
const _sun_angular_cos:f32=0.9990;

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
    _last_tick:Option<u64>,
    _last_up:Vec3,
}

pub(crate) struct sky_plugin;

impl Plugin for sky_plugin{
    fn build(&self,_app:&mut App){
        _app.insert_resource(GlobalAmbientLight{
            color:Color::srgb(0.28,0.32,0.42),
            brightness:28.0,
            ..default()
        })
            .init_resource::<sky_settings>()
            .init_resource::<skybox_state>()
            .add_systems(
                OnEnter(AppState::Planet),
                spawn_skybox,
            )
            .add_systems(
                Update,
                (
                    update_planet_lighting,
                    update_space_skybox,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn smooth_step(_edge0:f32,_edge1:f32,_value:f32)->f32{
    let _t=((_value-_edge0)/(_edge1-_edge0)).clamp(0.0,1.0);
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

fn create_skybox(
    _up:Vec3,
    _sun_direction:Vec3,
)->Image{
    let _size=128u32;
    let mut _data=vec![0u8;(_size*_size*6*4) as usize];

    let _sun_elevation=_up.dot(_sun_direction);

    let _day=smooth_step(-0.10,0.20,_sun_elevation);
    let _night=1.0-_day;

    let _twilight=1.0-smooth_step(
        0.015,
        0.26,
        _sun_elevation.abs(),
    );

    let _day_zenith=Vec3::new(0.045,0.16,0.40);
    let _day_horizon=Vec3::new(0.16,0.32,0.49);

    let _night_zenith=Vec3::new(0.001,0.002,0.008);
    let _night_horizon=Vec3::new(0.004,0.008,0.018);

    let _twilight_zenith=Vec3::new(0.12,0.065,0.15);
    let _twilight_horizon=Vec3::new(0.78,0.24,0.075);

    let _sunrise_color=Vec3::new(1.0,0.48,0.19);
    let _day_sun_color=Vec3::new(1.0,0.82,0.55);

    for _face in 0..6u32{
        for _y in 0.._size{
            for _x in 0.._size{
                let _direction=cube_direction(
                    _face,
                    _x,
                    _y,
                    _size,
                );

                let _height=_direction.dot(_up);
                let _sky_height=_height.clamp(0.0,1.0).powf(0.65);

                let _day_color=_day_horizon.lerp(
                    _day_zenith,
                    _sky_height,
                );

                let _night_color=_night_horizon.lerp(
                    _night_zenith,
                    _sky_height,
                );

                let _twilight_color=_twilight_horizon.lerp(
                    _twilight_zenith,
                    _sky_height,
                );

                let mut _color=_night_color.lerp(
                    _day_color,
                    _day,
                );

                let _twilight_weight=_twilight*(
                    1.0-smooth_step(
                        0.14,
                        0.95,
                        _sky_height,
                    )
                );

                _color=_color.lerp(
                    _twilight_color,
                    _twilight_weight,
                );

                let _sun_alignment=_direction.dot(_sun_direction);

                if _height>0.0{
                    let _star_hash=hash(
                        _face.wrapping_mul(0x9e3779b9)
                        ^_x.wrapping_mul(0x85ebca6b)
                        ^_y.wrapping_mul(0xc2b2ae35),
                    );

                    if _star_hash%850==0{
                        let _star_strength=(
                            0.045+(_star_hash%45) as f32/1000.0
                        )*_night.powi(2);

                        _color+=Vec3::splat(_star_strength);
                    }

                    let _near_sun=smooth_step(
                        0.90,
                        0.998,
                        _sun_alignment,
                    );

                    let _sun_glow=_near_sun
                        *_twilight
                        *0.45;

                    _color+=Vec3::new(
                        0.30,
                        0.075,
                        0.018,
                    )*_sun_glow;

                    if _sun_elevation>0.0
                        &&_sun_alignment>_sun_angular_cos
                    {
                        _color=_sunrise_color.lerp(
                            _day_sun_color,
                            _day,
                        );
                    }
                }

                let _color=_color.clamp(
                    Vec3::ZERO,
                    Vec3::ONE,
                );

                let _offset=(
                    (_face*_size*_size+_y*_size+_x)*4
                ) as usize;

                _data[_offset]=(_color.x*255.0) as u8;
                _data[_offset+1]=(_color.y*255.0) as u8;
                _data[_offset+2]=(_color.z*255.0) as u8;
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

    _state._last_tick=None;
    _state._last_up=Vec3::ZERO;
}

fn update_space_skybox(
    mut _commands:Commands,
    mut _images:ResMut<Assets<Image>>,
    mut _state:ResMut<skybox_state>,
    _settings:Res<sky_settings>,
    _simulation:Res<simulation_state>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _cameras:Query<(
        Entity,
        Option<&mut Skybox>,
    ),With<Camera3d>>,
){
    let Some(_handle)=_state._image.clone()else{
        return;
    };

    let _up=(
        _camera.translation-_settings._planet_center
    ).normalize_or_zero();

    let _up=if _up==Vec3::ZERO{
        Vec3::Y
    }else{
        _up
    };

    let _tick=_simulation._clock.tick_index();

    let _needs_update=
        _state._last_tick!=Some(_tick)
        ||_state._last_up.dot(_up)<0.999999;

    if _needs_update{
        let _sun_direction=Vec3::from_array(
            _simulation._clock.sun_direction()
        );

        if let Some(mut _image)=_images.get_mut(&_handle){
            *_image=create_skybox(
                _up,
                _sun_direction,
            );
        }

        _state._last_tick=Some(_tick);
        _state._last_up=_up;
    }

    for (_entity,_skybox) in &mut _cameras{
        if !_settings._enabled{
            if _skybox.is_some(){
                _commands.entity(_entity).remove::<Skybox>();
            }

            continue;
        }

        match _skybox{
            Some(mut _skybox)=>{
                _skybox.image=Some(_handle.clone());
                _skybox.brightness=_skybox_brightness;
            }
            None=>{
                _commands.entity(_entity).insert(Skybox{
                    image:Some(_handle.clone()),
                    brightness:_skybox_brightness,
                    ..default()
                });
            }
        }
    }
}

fn update_planet_lighting(
    _simulation:Res<simulation_state>,
    _settings:Res<sky_settings>,
    _camera:Single<&Transform,With<Camera3d>>,
    mut _ambient:ResMut<GlobalAmbientLight>,
    mut _lights:Query<
        (&mut DirectionalLight,&mut Transform),
        (With<planet_light>,Without<Camera3d>),
    >,
){
    let _sun_direction=Vec3::from_array(
        _simulation._clock.sun_direction()
    ).normalize_or_zero();

    let _daylight=_simulation._clock.daylight().clamp(0.0,1.0);

    _ambient.color=Color::srgb(0.28,0.32,0.42);
    _ambient.brightness=28.0+27.0*_daylight;

    let _target=_settings._planet_center;

    let _look_up=if _sun_direction.dot(Vec3::Y).abs()>0.98{
        Vec3::Z
    }else{
        Vec3::Y
    };

    for (mut _light,mut _transform) in &mut _lights{
        _light.illuminance=_sun_illuminance*_daylight;
        _light.shadow_maps_enabled=true;

        *_transform=Transform::from_translation(
            _target+_sun_direction*10000.0
        ).looking_at(
            _target,
            _look_up,
        );
    }
}
