
use bevy::prelude::*;
use bevy::light::{
    Atmosphere,
    AtmosphereEnvironmentMapLight,
    Skybox,
};
use bevy::light::atmosphere::{
    Falloff,
    PhaseFunction,
    ScatteringMedium,
    ScatteringTerm,
};
use bevy::pbr::{
    AtmosphereMode,
    AtmosphereSettings,
};
use bevy::render::render_resource::{
    TextureViewDescriptor,
    TextureViewDimension,
};
use crate::AppState;

#[derive(Resource)]
pub(crate) struct sky_settings{
    pub(crate) _enabled:bool,
    pub(crate) _planet_center:Vec3,
    pub(crate) _planet_radius:f32,
    pub(crate) _atmosphere_height:f32,
    pub(crate) _world_units_per_meter:f32,
    pub(crate) _density_multiplier:f32,
    pub(crate) _ground_albedo:Vec3,
    pub(crate) _aerial_view_lut_max_distance:f32,
}

impl Default for sky_settings{
    fn default()->Self{
        Self{
            _enabled:true,
            _planet_center:Vec3::ZERO,
            _planet_radius:3000.0,
            _atmosphere_height:60.0,
            _world_units_per_meter:0.001,
            _density_multiplier:1.0,
            _ground_albedo:Vec3::splat(0.18),
            _aerial_view_lut_max_distance:15000.0,
        }
    }
}

impl sky_settings{
    pub(crate) fn set_enabled(&mut self,_enabled:bool){
        self._enabled=_enabled;
    }

    pub(crate) fn set_density(&mut self,_density:f32){
        self._density_multiplier=_density.clamp(0.0,5.0);
    }

    pub(crate) fn set_height(&mut self,_height:f32){
        self._atmosphere_height=_height.max(0.0);
    }

    pub(crate) fn set_radius(&mut self,_radius:f32){
        self._planet_radius=_radius.max(1.0);
    }

    pub(crate) fn set_center(&mut self,_center:Vec3){
        self._planet_center=_center;
    }

    pub(crate) fn set_aerial_distance(&mut self,_distance:f32){
        self._aerial_view_lut_max_distance=_distance.max(1000.0);
    }

    pub(crate) fn set_ground_albedo(&mut self,_albedo:Vec3){
        self._ground_albedo=_albedo.clamp(Vec3::ZERO,Vec3::ONE);
    }
}

#[derive(Resource,Default)]
struct skybox_state{
    _image:Option<Handle<Image>>,
    _configured:bool,
}

#[derive(Component)]
struct sky_atmosphere;

pub(crate) struct sky_plugin;

impl Plugin for sky_plugin{
    fn build(&self,_app:&mut App){
        _app.init_resource::<sky_settings>()
            .init_resource::<skybox_state>()
            .add_systems(
                OnEnter(AppState::Planet),
                (
                    load_space_skybox,
                    spawn_sky_atmosphere,
                ).chain(),
            )
            .add_systems(
                Update,
                (
                    sync_sky_cameras,
                    update_sky_atmosphere,
                    update_space_skybox,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn build_clear_medium(_density:f32)->ScatteringMedium{
    let _density=_density.max(0.0);

    ScatteringMedium::new(
        128,
        128,
        [
            ScatteringTerm{
                absorption:Vec3::ZERO,
                scattering:Vec3::new(
                    5.802e-6,
                    13.558e-6,
                    33.100e-6,
                )*(_density*0.08),
                falloff:Falloff::Exponential{scale:12.5},
                phase:PhaseFunction::Rayleigh,
            },
            ScatteringTerm{
                absorption:Vec3::splat(3.996e-6)*(_density*0.005),
                scattering:Vec3::splat(0.444e-6)*(_density*0.005),
                falloff:Falloff::Exponential{scale:83.5},
                phase:PhaseFunction::Mie{asymmetry:0.8},
            },
            ScatteringTerm{
                absorption:Vec3::new(
                    0.650e-6,
                    1.881e-6,
                    0.085e-6,
                )*(_density*0.05),
                scattering:Vec3::ZERO,
                falloff:Falloff::Tent{
                    center:0.75,
                    width:0.3,
                },
                phase:PhaseFunction::Isotropic,
            },
        ],
    )
}

fn load_space_skybox(
    _asset_server:Res<AssetServer>,
    mut _state:ResMut<skybox_state>,
){
    _state._image=Some(
        _asset_server.load("textures/space/space_cubemap.png")
    );
    _state._configured=false;
}

fn spawn_sky_atmosphere(
    mut _commands:Commands,
    mut _media:ResMut<Assets<ScatteringMedium>>,
    _settings:Res<sky_settings>,
){
    let _world_units_per_meter=
        _settings._world_units_per_meter.max(0.000001);

    let _medium=_media.add(
        build_clear_medium(_settings._density_multiplier)
    );

    let _inner_radius=
        _settings._planet_radius/_world_units_per_meter;

    let _outer_radius=(
        _settings._planet_radius+_settings._atmosphere_height
    )/_world_units_per_meter;

    _commands.spawn((
        Atmosphere{
            inner_radius:_inner_radius,
            outer_radius:_outer_radius.max(_inner_radius+1.0),
            ground_albedo:_settings._ground_albedo,
            medium:_medium,
        },
        Transform::from_translation(_settings._planet_center)
            .with_scale(Vec3::splat(_world_units_per_meter)),
        sky_atmosphere,
        DespawnOnExit(AppState::Planet),
    ));
}

fn sync_sky_cameras(
    mut _commands:Commands,
    _settings:Res<sky_settings>,
    mut _cameras:Query<(
        Entity,
        Option<&mut AtmosphereSettings>,
        Has<AtmosphereEnvironmentMapLight>,
        &GlobalTransform,
    ),With<Camera3d>>,
){
    let _outer_radius=
        _settings._planet_radius+_settings._atmosphere_height;

    for (
        _entity,
        _camera_settings,
        _has_environment,
        _global_transform,
    ) in &mut _cameras{
        let _camera_distance=(
            _global_transform.translation()-_settings._planet_center
        ).length();

        let _mode=if _camera_distance>_outer_radius+5.0{
            AtmosphereMode::Raymarched
        }else{
            AtmosphereMode::LookupTexture
        };

        if _settings._enabled{
            match _camera_settings{
                Some(mut _camera_settings)=>{
                    _camera_settings.aerial_view_lut_max_distance=
                        _settings._aerial_view_lut_max_distance;

                    _camera_settings.rendering_method=_mode;
                }
                None=>{
                    _commands.entity(_entity).insert(
                        AtmosphereSettings{
                            aerial_view_lut_max_distance:
                                _settings._aerial_view_lut_max_distance,
                            rendering_method:_mode,
                            ..default()
                        }
                    );
                }
            }
        }else if _camera_settings.is_some(){
            _commands.entity(_entity).remove::<AtmosphereSettings>();
        }

        if _has_environment{
            _commands.entity(_entity)
                .remove::<AtmosphereEnvironmentMapLight>();
        }
    }
}

fn update_sky_atmosphere(
    _settings:Res<sky_settings>,
    mut _media:ResMut<Assets<ScatteringMedium>>,
    mut _atmospheres:Query<(&mut Atmosphere,&mut Transform),With<sky_atmosphere>>,
){
    if !_settings.is_changed(){
        return;
    }

    let _world_units_per_meter=
        _settings._world_units_per_meter.max(0.000001);

    let _inner_radius=
        _settings._planet_radius/_world_units_per_meter;

    let _outer_radius=(
        _settings._planet_radius+_settings._atmosphere_height
    )/_world_units_per_meter;

    for (mut _atmosphere,mut _transform) in &mut _atmospheres{
        if let Some(mut _medium)=_media.get_mut(_atmosphere.medium.id()){
            *_medium=build_clear_medium(_settings._density_multiplier);
        }

        _atmosphere.inner_radius=_inner_radius;
        _atmosphere.outer_radius=_outer_radius.max(_inner_radius+1.0);
        _atmosphere.ground_albedo=_settings._ground_albedo;

        _transform.translation=_settings._planet_center;
        _transform.scale=Vec3::splat(_world_units_per_meter);
    }
}

fn update_space_skybox(
    mut _commands:Commands,
    _asset_server:Res<AssetServer>,
    mut _images:ResMut<Assets<Image>>,
    mut _state:ResMut<skybox_state>,
    mut _cameras:Query<(Entity,Option<&mut Skybox>),With<Camera3d>>,
){
    let Some(_handle)=_state._image.clone()else{
        return;
    };

    if !_state._configured{
        if !_asset_server.load_state(&_handle).is_loaded(){
            return;
        }

        let Some(mut _image)=_images.get_mut(&_handle)else{
            return;
        };

        if _image.texture_descriptor.array_layer_count()==1{
            let _layers=_image.height()/_image.width().max(1);

            if _layers!=6{
                error!("SPACE CUBEMAP MUST HAVE SIX VERTICAL FACES");
                _state._configured=true;
                return;
            }

            if let Err(_error)=_image.reinterpret_stacked_2d_as_array(_layers){
                error!("FAILED TO CONFIGURE SPACE CUBEMAP: {:?}",_error);
                _state._configured=true;
                return;
            }

            _image.texture_view_descriptor=Some(
                TextureViewDescriptor{
                    dimension:Some(TextureViewDimension::Cube),
                    ..default()
                }
            );
        }

        _state._configured=true;
    }

    for (_entity,_skybox) in &mut _cameras{
        match _skybox{
            Some(mut _skybox)=>{
                _skybox.image=Some(_handle.clone());
                _skybox.brightness=20.0;
            }
            None=>{
                _commands.entity(_entity).insert(Skybox{
                    image:Some(_handle.clone()),
                    brightness:20.0,
                    ..default()
                });
            }
        }
    }
}
