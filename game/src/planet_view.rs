use std::collections::{HashMap, HashSet};

use bevy::image::{ImageAddressMode, ImageLoaderSettings};
use bevy::light::cascade::CascadeShadowConfigBuilder;
use bevy::light::{DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use sim::glam::DVec3;
use sim::planet::{ChunkKey, Planet, PlanetParams};

use crate::AppState;
use crate::planet_mesh;
use crate::player_controller::{self, player_observer};

#[derive(Resource)]
pub struct PlanetRes {
    pub planet: Planet,
    pub material: Handle<StandardMaterial>,
    pub loaded: HashMap<ChunkKey, (Entity, Handle<Mesh>)>,
    _initial_chunks: HashSet<ChunkKey>,
    pub generated: bool,
}

#[derive(Resource)]
pub struct planet_res {
    pub _planet: Planet,
    pub _material: Handle<StandardMaterial>,
    pub _loaded: HashMap<ChunkKey, (Entity, Handle<Mesh>)>,
    _initial_chunks: HashSet<ChunkKey>,
    pub _generated: bool,
    pub _surface_gravity: f64,
}

#[derive(Resource)]
pub struct stream_settings {
    pub _view_distance: f64,
    pub _budget: usize,
}

impl Default for stream_settings {
    fn default() -> Self {
        Self {
            _view_distance: 300.0,
            _budget: 2,
        }
    }
}

#[derive(Component)]
pub(crate) struct planet_light;

#[derive(Component)]
pub(crate) struct sun_visual;

#[derive(Component)]
pub(crate) struct moon_light;

#[derive(Component)]
pub(crate) struct moon_visual;

pub struct planet_plugin;

impl Plugin for planet_plugin {
    fn build(&self, _app: &mut App) {
        _app.init_resource::<stream_settings>()
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .add_systems(
                OnEnter(AppState::Planet),
                (spawn_planet, player_controller::spawn_player).chain(),
            )
            .add_systems(
                Update,
                stream_chunks
                    .after(player_controller::player_update)
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

fn spawn_planet(
    mut _commands: Commands,
    mut _materials: ResMut<Assets<StandardMaterial>>,
    mut _meshes: ResMut<Assets<Mesh>>,
    _asset_server: Res<AssetServer>,
    _settings: Res<stream_settings>,
) {
    let _planet = Planet::new(PlanetParams {
        radius: 3000.0,
        cells_per_face: 2048,
        chunk_cells: 32,
        seed: 1,
        amplitude: 40.0,
        wavelength: 500.0,
    });

    let _up = DVec3::Y;

    let _initial_chunks: HashSet<ChunkKey> = _planet
        .chunks_near(_up, _settings._view_distance / _planet.radius())
        .into_iter()
        .map(|(_key, _)| _key)
        .collect();

    let _texture = _asset_server
        .load_builder()
        .with_settings::<ImageLoaderSettings>(|_settings| {
            _settings
                .sampler
                .get_or_init_descriptor()
                .set_address_mode(ImageAddressMode::Repeat)
                .set_anisotropic_filter(16);
        })
        .load("textures/grass.jpeg");

    let _material = _materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.72, 0.72),
        base_color_texture: Some(_texture),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.0,
        ..default()
    });

    let _sun_mesh = _meshes.add(Sphere::new(1.0).mesh().uv(128, 64));

    let _sun_material = _materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.42),
        emissive: LinearRgba::rgb(6.0, 2.8, 0.9),
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    let _moon_mesh = _meshes.add(Sphere::new(1.0).mesh().uv(96, 48));

    let _moon_material = _materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.97, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    _commands.spawn((
        Mesh3d(_sun_mesh),
        MeshMaterial3d(_sun_material),
        Transform::from_scale(Vec3::splat(18.0)),
        Visibility::Hidden,
        sun_visual,
        NotShadowCaster,
        NotShadowReceiver,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        Mesh3d(_moon_mesh),
        MeshMaterial3d(_moon_material),
        Transform::from_scale(Vec3::splat(18.0)),
        Visibility::Hidden,
        moon_visual,
        NotShadowCaster,
        NotShadowReceiver,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: 10000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.03,
            shadow_normal_bias: 1.2,
            ..default()
        },
        Transform::IDENTITY.looking_to(Vec3::NEG_Y, Vec3::Z),
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.1,
            maximum_distance: 300.0,
            first_cascade_far_bound: 12.0,
            overlap_proportion: 0.2,
        }
        .build(),
        planet_light,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.82, 0.88, 1.0),
            illuminance: 0.0,
            shadow_maps_enabled: false,
            shadow_depth_bias: 0.03,
            shadow_normal_bias: 1.2,
            ..default()
        },
        Transform::IDENTITY.looking_to(Vec3::NEG_Y, Vec3::Z),
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 0.1,
            maximum_distance: 200.0,
            first_cascade_far_bound: 20.0,
            overlap_proportion: 0.2,
        }
        .build(),
        moon_light,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.insert_resource(planet_res {
        _planet,
        _material,
        _loaded: HashMap::new(),
        _initial_chunks,
        _generated: false,
        _surface_gravity: 22.0,
    });

    info!("Planet generation started");
}

fn stream_chunks(
    mut _commands: Commands,
    _time: Res<Time>,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _res: ResMut<planet_res>,
    _settings: Res<stream_settings>,
    _observer: Res<player_observer>,
    mut _scan_timer: Local<f32>,
    mut _candidate_keys: Local<Vec<ChunkKey>>,
    mut _keep_keys: Local<HashSet<ChunkKey>>,
) {
    let _pos = _observer._position;

    if _pos.length() < 1.0 {
        return;
    }

    let _dir = _pos.normalize();
    let _view = _settings._view_distance / _res._planet.radius();
    let _unload = _view * 1.15 + 0.005;

    *_scan_timer += _time.delta_secs();

    if *_scan_timer >= 0.15 || _candidate_keys.is_empty() {
        *_scan_timer = 0.0;

        *_candidate_keys = _res
            ._planet
            .chunks_near(_dir, _view)
            .into_iter()
            .map(|(_key, _)| _key)
            .collect();

        *_keep_keys = _res
            ._planet
            .chunks_near(_dir, _unload)
            .into_iter()
            .map(|(_key, _)| _key)
            .collect();
    }

    let _far: Vec<ChunkKey> = _res
        ._loaded
        .keys()
        .copied()
        .filter(|_key| !_keep_keys.contains(_key))
        .collect();

    for _key in _far {
        if let Some((_entity, _)) = _res._loaded.remove(&_key) {
            _commands.entity(_entity).despawn();
        }
    }

    let mut _built = 0;

    for _key in _candidate_keys.iter().copied() {
        if _built >= _settings._budget {
            break;
        }

        if _res._loaded.contains_key(&_key) {
            continue;
        }

        let _handle = _meshes.add(planet_mesh::build_chunk_mesh(&_res._planet, _key));

        let _entity = _commands
            .spawn((
                Mesh3d(_handle.clone()),
                MeshMaterial3d(_res._material.clone()),
                DespawnOnExit(AppState::Planet),
            ))
            .id();

        _res._loaded.insert(_key, (_entity, _handle));

        _built += 1;
    }

    if !_res._generated {
        _res._generated = _res
            ._initial_chunks
            .iter()
            .all(|_key| _res._loaded.contains_key(_key));

        if _res._generated {
            info!("Planet generation completed");
        }
    }
}
