
use bevy::prelude::*;
use bevy::light::Atmosphere;
use bevy::light::atmosphere::ScatteringMedium;
use bevy::pbr::AtmosphereSettings;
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
            _density_multiplier:0.25,
            _ground_albedo:Vec3::splat(0.18),
            _aerial_view_lut_max_distance:500_000.0,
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

#[derive(Component)]
struct sky_atmosphere;

pub(crate) struct sky_plugin;

impl Plugin for sky_plugin{
    fn build(&self,_app:&mut App){
        _app.init_resource::<sky_settings>()
            .add_systems(
                OnEnter(AppState::Planet),
                spawn_sky_atmosphere,
            )
            .add_systems(
                Update,
                (
                    sync_sky_cameras,
                    update_sky_atmosphere,
                )
                    .chain()
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

fn spawn_sky_atmosphere(
    mut _commands:Commands,
    mut _media:ResMut<Assets<ScatteringMedium>>,
    _settings:Res<sky_settings>,
){
    let _world_units_per_meter=_settings._world_units_per_meter.max(0.000001);

    let _medium=_media.add(
        ScatteringMedium::earth(128,128)
            .with_density_multiplier(_settings._density_multiplier.max(0.0))
    );

    let _inner_radius=_settings._planet_radius/_world_units_per_meter;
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
    ),With<Camera3d>>,
){
    for (_entity,_camera_settings) in &mut _cameras{
        if _settings._enabled{
            match _camera_settings{
                Some(mut _camera_settings)=>{
                    if (
                        _camera_settings.aerial_view_lut_max_distance
                        -_settings._aerial_view_lut_max_distance
                    ).abs()>1.0{
                        _camera_settings.aerial_view_lut_max_distance=
                            _settings._aerial_view_lut_max_distance;
                    }
                }
                None=>{
                    _commands.entity(_entity).insert(
                        AtmosphereSettings{
                            aerial_view_lut_max_distance:
                                _settings._aerial_view_lut_max_distance,
                            ..default()
                        }
                    );
                }
            }
        }else if _camera_settings.is_some(){
            _commands.entity(_entity).remove::<AtmosphereSettings>();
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

    let _world_units_per_meter=_settings._world_units_per_meter.max(0.000001);
    let _inner_radius=_settings._planet_radius/_world_units_per_meter;
    let _outer_radius=(
        _settings._planet_radius+_settings._atmosphere_height
    )/_world_units_per_meter;

    for (mut _atmosphere,mut _transform) in &mut _atmospheres{
        if let Some(mut _medium)=_media.get_mut(_atmosphere.medium.id()){
            *_medium=ScatteringMedium::earth(128,128)
                .with_density_multiplier(_settings._density_multiplier.max(0.0));
        }

        _atmosphere.inner_radius=_inner_radius;
        _atmosphere.outer_radius=_outer_radius.max(_inner_radius+1.0);
        _atmosphere.ground_albedo=_settings._ground_albedo;

        _transform.translation=_settings._planet_center;
        _transform.scale=Vec3::splat(_world_units_per_meter);
    }
}
