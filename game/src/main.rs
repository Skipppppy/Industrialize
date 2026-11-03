mod terrain_mesh;

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use sim::player::{Player, PlayerInput, PlayerParams};
use sim::terrain::{demo_height, HeightGrid};

/// true — ровный пол, false — холмы (коллизия работает на обоих)
const FLAT_WORLD: bool = true;
const EYE_HEIGHT: f32 = 1.7; // камера над ногами, метров
const MOUSE_SENS: f32 = 0.002; // радиан на пиксель

#[derive(States, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum AppState {
    #[default]
    InGame,
    Menu,
}

/// Данные земли, чтобы игрок мог спрашивать «какая тут высота»
#[derive(Resource)]
struct WorldHeights(HeightGrid);

/// Камера игрока: тело из sim + углы взгляда
#[derive(Component)]
struct PlayerCam {
    body: Player,
    yaw: f32,
    pitch: f32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<AppState>()
        .add_systems(OnEnter(AppState::InGame), (spawn_world, grab_cursor))
        .add_systems(OnEnter(AppState::Menu), (spawn_menu_camera, release_cursor))
        .add_systems(Update, player_update.run_if(in_state(AppState::InGame)))
        .add_systems(Update, switch_state)
        .run();
}

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 257×257 точек по 1 м = мир 256×256 м
    let grid = if FLAT_WORLD {
        HeightGrid::from_fn(257, 1.0, |_, _| 0.0)
    } else {
        HeightGrid::from_fn(257, 1.0, demo_height)
    };

    let center = grid.extent() / 2.0;
    // появляемся на 5 м над землёй и сразу падаем: видно, что гравитация работает
    let spawn = [center, grid.height_at(center, center) + 5.0, center];
    let mesh = meshes.add(terrain_mesh::build_mesh(&grid));

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.95,
            ..default()
        })),
        DespawnOnExit(AppState::InGame),
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(center + 40.0, 120.0, center + 20.0)
            .looking_at(Vec3::new(center, 0.0, center), Vec3::Y),
        DespawnOnExit(AppState::InGame),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::from(spawn) + Vec3::Y * EYE_HEIGHT),
        PlayerCam { body: Player::new(spawn), yaw: 0.0, pitch: 0.0 },
        DespawnOnExit(AppState::InGame),
    ));

    commands.insert_resource(WorldHeights(grid));
}

fn spawn_menu_camera(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::Menu)));
}

fn grab_cursor(mut cursor: Single<&mut CursorOptions>) {
    cursor.grab_mode = CursorGrabMode::Locked;
    cursor.visible = false;
}

fn release_cursor(mut cursor: Single<&mut CursorOptions>) {
    cursor.grab_mode = CursorGrabMode::None;
    cursor.visible = true;
}

/// Esc: выйти из мира в пустое меню и обратно (мир при возврате создаётся заново).
fn switch_state(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(match state.get() {
            AppState::InGame => AppState::Menu,
            AppState::Menu => AppState::InGame,
        });
    }
}

/// Читает мышь и клавиши, двигает тело в sim, ставит камеру.
fn player_update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    world: Res<WorldHeights>,
    mut query: Query<(&mut Transform, &mut PlayerCam)>,
) {
    let Ok((mut tf, mut cam)) = query.single_mut() else {
        return;
    };

    // Взгляд: мышь вправо = поворот вправо, мышь вниз = взгляд вниз
    cam.yaw -= motion.delta.x * MOUSE_SENS;
    cam.pitch = (cam.pitch - motion.delta.y * MOUSE_SENS).clamp(-1.54, 1.54);

    // Клавиши -> PlayerInput (sim ничего не знает про клавиатуру)
    let mut forward = 0.0;
    let mut right = 0.0;
    if keys.pressed(KeyCode::KeyW) { forward += 1.0; }
    if keys.pressed(KeyCode::KeyS) { forward -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { right += 1.0; }
    if keys.pressed(KeyCode::KeyA) { right -= 1.0; }

    let input = PlayerInput {
        forward,
        right,
        jump: keys.pressed(KeyCode::Space),
        sprint: keys.pressed(KeyCode::ShiftLeft),
        yaw: cam.yaw,
    };

    // Ограничиваем dt: после подвисания игрок не должен «телепортироваться»
    let dt = time.delta_secs().min(0.05);
    cam.body.step(&input, dt, &world.0, &PlayerParams::default());

    tf.translation = Vec3::from(cam.body.pos) + Vec3::Y * EYE_HEIGHT;
    tf.rotation = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0);
}