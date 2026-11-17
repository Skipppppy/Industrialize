
use bevy::asset::RenderAssetUsages;
use bevy::light::atmosphere::ScatteringMedium;
use bevy::light::{Atmosphere,Skybox};
use bevy::pbr::AtmosphereSettings;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d,
    TextureDimension,
    TextureFormat,
    TextureViewDescriptor,
    TextureViewDimension,
};
use crate::planet_view::planet_res;
use crate::AppState;
use crate::simulation::simulation_state;

#[derive(Resource)]
pub(crate) struct sky_settings{
    pub(crate) _enabled:bool,
    pub(crate) _planet_center:Vec3,
    pub(crate) _planet_radius:f32,
    pub(crate) _terrain_amplitude:f32,
    pub(crate) _atmosphere_height:f32,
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
            _terrain_amplitude:40.0,
            _atmosphere_height:60.0,
            _density_multiplier:0.05,
            _ground_albedo:Vec3::splat(0.18),
            _aerial_view_lut_max_distance:500.0,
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
        self._aerial_view_lut_max_distance=_distance.max(1.0);
    }

    pub(crate) fn set_ground_albedo(&mut self,_albedo:Vec3){
        self._ground_albedo=_albedo.clamp(Vec3::ZERO,Vec3::ONE);
    }
}

#[derive(Resource,Default)]
struct skybox_state{
    _image:Option<Handle<Image>>,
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
                    spawn_starfield,
                    spawn_sky_atmosphere,
                ).chain(),
            )
            .add_systems(
                Update,
                (
                    sync_planet_settings,
                    sync_sky_cameras,
                    update_sky_atmosphere,
                    update_space_skybox,
                    update_planet_lighting,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn next_random(_state:&mut u32)->u32{
    *_state^=*_state<<13;
    *_state^=*_state>>17;
    *_state^=*_state<<5;
    *_state
}

fn create_starfield()->Image{
    let _size=512u32;
    let mut _data=vec![0u8;(_size*_size*6*4) as usize];

    for _pixel in _data.chunks_exact_mut(4){
        _pixel[3]=255;
    }

    for _face in 0..6u32{
        let mut _rng=0x9E3779B9u32
            ^(_face+1).wrapping_mul(0x85EBCA6B);

        for _star in 0..400{
            let _x=next_random(&mut _rng)%_size;
            let _y=next_random(&mut _rng)%_size;
            let _brightness=(145+next_random(&mut _rng)%111) as u8;

            let _offset=((_face*_size*_size+_y*_size+_x)*4) as usize;

            _data[_offset]=_brightness;
            _data[_offset+1]=_brightness;
            _data[_offset+2]=_brightness;

            if next_random(&mut _rng)%32==0{
                let _neighbors=[
                    (-1i32,0i32),
                    (1,0),
                    (0,-1),
                    (0,1),
                ];

                for (_dx,_dy) in _neighbors{
                    let _nx=_x as i32+_dx;
                    let _ny=_y as i32+_dy;

                    if _nx<0||_ny<0||_nx>=_size as i32||_ny>=_size as i32{
                        continue;
                    }

                    let _neighbor_offset=(
                        (_face*_size*_size
                        +_ny as u32*_size
                        +_nx as u32)*4
                    ) as usize;

                    let _dim=(_brightness/3).max(1);

                    _data[_neighbor_offset]=_dim;
                    _data[_neighbor_offset+1]=_dim;
                    _data[_neighbor_offset+2]=_dim;
                }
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

fn spawn_starfield(
    mut _images:ResMut<Assets<Image>>,
    mut _state:ResMut<skybox_state>,
){
    _state._image=Some(_images.add(create_starfield()));
}

fn spawn_sky_atmosphere(
    mut _commands:Commands,
    mut _media:ResMut<Assets<ScatteringMedium>>,
    _settings:Res<sky_settings>,
){
    let _medium=_media.add(
        ScatteringMedium::earth(128,128)
            .with_density_multiplier(_settings._density_multiplier)
    );

    let _inner_radius=(
        _settings._planet_radius-_settings._terrain_amplitude
    ).max(1.0);

    let _outer_radius=(
        _settings._planet_radius
        +_settings._terrain_amplitude
        +_settings._atmosphere_height
    ).max(_inner_radius+1.0);

    _commands.spawn((
        Atmosphere{
            inner_radius:_inner_radius,
            outer_radius:_outer_radius,
            ground_albedo:_settings._ground_albedo,
            medium:_medium,
        },
        Transform::from_translation(_settings._planet_center),
        sky_atmosphere,
        DespawnOnExit(AppState::Planet),
    ));
}

fn sync_planet_settings(
    _planet:Res<planet_res>,
    mut _settings:ResMut<sky_settings>,
){
    if !_planet.is_added()&&!_planet.is_changed(){
        return;
    }

    _settings._planet_radius=_planet._planet.radius() as f32;
    _settings._terrain_amplitude=
        _planet._planet.params().amplitude.abs() as f32;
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
                    _camera_settings.aerial_view_lut_max_distance=
                        _settings._aerial_view_lut_max_distance;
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

    let _inner_radius=(
        _settings._planet_radius-_settings._terrain_amplitude
    ).max(1.0);

    let _outer_radius=(
        _settings._planet_radius
        +_settings._terrain_amplitude
        +_settings._atmosphere_height
    ).max(_inner_radius+1.0);

    for (mut _atmosphere,mut _transform) in &mut _atmospheres{
        if let Some(mut _medium)=_media.get_mut(_atmosphere.medium.id()){
            *_medium=ScatteringMedium::earth(128,128)
                .with_density_multiplier(_settings._density_multiplier);
        }

        _atmosphere.inner_radius=_inner_radius;
        _atmosphere.outer_radius=_outer_radius;
        _atmosphere.ground_albedo=_settings._ground_albedo;

        _transform.translation=_settings._planet_center;
        _transform.scale=Vec3::ONE;
    }
}

fn update_space_skybox(
    mut _commands:Commands,
    _state:Res<skybox_state>,
    _simulation:Res<simulation_state>,
    mut _cameras:Query<(
        Entity,
        Option<&mut Skybox>,
    ),With<Camera3d>>,
){
    let Some(_image)=&_state._image else{
        return;
    };

    let _brightness=8.0*_simulation._clock.star_visibility();

    for (_entity,_skybox) in &mut _cameras{
        match _skybox{
            Some(mut _skybox)=>{
                _skybox.image=Some(_image.clone());
                _skybox.brightness=_brightness;
            }
            None=>{
                _commands.entity(_entity).insert(Skybox{
                    image:Some(_image.clone()),
                    brightness:_brightness,
                    ..default()
                });
            }
        }
    }
}
fn update_planet_lighting(
    _simulation:Res<simulation_state>,
    _settings:Res<sky_settings>,
    mut _lights:Query<(
        &mut DirectionalLight,
        &mut Transform,
    )>,
){
    if !_simulation.is_changed(){
        return;
    }

    let _direction=Vec3::from_array(
        _simulation._clock.sun_direction()
    );

    let _target=_settings._planet_center;

    let _up=if _direction.dot(Vec3::Y).abs()>0.98{
        Vec3::Z
    }else{
        Vec3::Y
    };

    for (mut _light,mut _transform) in &mut _lights{
        _light.illuminance=
            5000.0*_simulation._clock.daylight();

        *_transform=Transform::from_translation(
            _target+_direction*10000.0
        ).looking_at(_target,_up);
    }
}
