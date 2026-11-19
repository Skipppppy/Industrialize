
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

const _sun_illuminance:f32=8000.0;
const _ambient_brightness:f32=6.0;
const _skybox_brightness:f32=65.0;
const _sun_radius_cos:f32=0.9990;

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
            color:Color::srgb(0.22,0.25,0.34),
            brightness:_ambient_brightness,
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

    let _sun_direction=_sun_direction.normalize_or_zero();
    let _sun_elevation=_up.dot(_sun_direction);

    let _day=smooth_step(-0.12,0.18,_sun_elevation);
    let _night=1.0-_day;

    let _twilight=1.0-smooth_step(
        0.015,
        0.22,
        _sun_elevation.abs(),
    );

    let _day_zenith=Vec3::new(0.045,0.16,0.40);
    let _day_horizon=Vec3::new(0.16,0.32,0.49);

    let _night_zenith=Vec3::new(0.001,0.002,0.008);
    let _night_horizon=Vec3::new(0.004,0.008,0.018);

    let _twilight_zenith=Vec3::new(0.16,0.065,0.12);
    let _twilight_horizon=Vec3::new(0.78,0.25,0.075);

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

                if _height>0.0{
                    let _sun_alignment=_direction.dot(
                        _sun_direction
                    );

                    let _near_sun=smooth_step(
                        0.94,
                        0.9995,
                        _sun_alignment,
                    );

                    let _horizon_mask=1.0-smooth_step(
                        0.0,
                        0.75,
                        _sky_height,
                    );

                    let _twilight_weight=
                        _near_sun
                        *_horizon_mask
                        *_twilight;

                    _color=_color.lerp(
                        _twilight_color,
                        _twilight_weight,
                    );

                    let _glow=_near_sun.powf(3.0)
                        *_twilight
                        *_horizon_mask
                        *0.35;

                    _color+=Vec3::new(
                        0.30,
                        0.075,
                        0.018,
                    )*_glow;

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

                    if _sun_elevation>-0.06
                        &&_sun_alignment>_sun_radius_cos
                    {
                        let _sun_color=Vec3::new(
                            1.0,
                            0.45,
                            0.18,
                        ).lerp(
                            Vec3::new(1.0,0.88,0.68),
                            _day,
                        );

                        _color=_sun_color;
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
        ).normalize_or_zero();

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


fn interpolated_sun_direction(
    _simulation:&simulation_state,
    _fixed_time:&Time<Fixed>,
)->Vec3{
    let _clock=&_simulation._clock;

    let _phase=(
        _clock.cycle_tick() as f64
        +_fixed_time.overstep_fraction_f64()
    )/_clock.cycle_ticks() as f64;

    let _angle=_phase*std::f64::consts::TAU;

    Vec3::new(
        _angle.cos() as f32,
        _angle.sin() as f32,
        0.0,
    ).normalize_or_zero()
}

fn update_planet_lighting(
    _simulation:Res<simulation_state>,
    _fixed_time:Res<Time<Fixed>>,
    _settings:Res<sky_settings>,
    mut _ambient:ResMut<GlobalAmbientLight>,
    mut _lights:Query<
        (&mut DirectionalLight,&mut Transform),
        With<planet_light>,
    >,
){
    let _sun_direction=interpolated_sun_direction(
        &_simulation,
        &_fixed_time,
    );

    if _sun_direction==Vec3::ZERO{
        return;
    }

    let _target=_settings._planet_center;

    let _look_up=if _sun_direction.dot(Vec3::Y).abs()>0.98{
        Vec3::Z
    }else{
        Vec3::Y
    };

    _ambient.brightness=18.0;

    let _light_anchor=_target+Vec3::Y*10000.0;

    for (mut _light,mut _transform) in &mut _lights{
        _light.illuminance=8000.0;
        _light.shadow_maps_enabled=false;
        _light.shadow_depth_bias=0.04;
        _light.shadow_normal_bias=2.5;

        *_transform=Transform::from_translation(
            _light_anchor
        ).looking_at(
            _light_anchor-_sun_direction,
            _look_up,
        );
    }
}
